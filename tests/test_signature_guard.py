"""Страж сигнатур: вызовы собственных методов в uniproxy.py должны совпадать с объявлением.

Регрессия 09.12: в _wake_reply пропал позиционный аргумент _speak_sentences, тесты этого не
заметили (тело подменялось моком), и станция озвучила «произошла ошибка».
"""
import ast
import re
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1] / "alice_server" / "uniproxy.py"


def _find_problems(tree) -> list[str]:
    problems = []
    for cls in (n for n in tree.body if isinstance(n, ast.ClassDef)):
        methods = {n.name: n for n in cls.body if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))}
        if not methods:
            continue
        for node in ast.walk(cls):
            if not isinstance(node, ast.Call):
                continue
            func = node.func
            if not (isinstance(func, ast.Attribute) and isinstance(func.value, ast.Name) and func.value.id == "self"):
                continue
            fn = methods.get(func.attr)
            if fn is None:
                continue
            args = fn.args
            names = [p.arg for p in list(args.posonlyargs) + list(args.args)]
            defaults = [None] * (len(names) - len(args.defaults)) + list(args.defaults)
            if args.vararg or args.kwarg or any(isinstance(a, ast.Starred) for a in node.args):
                continue
            own = names[1:] if names and names[0] == "self" else names
            given = set(own[: len(node.args)]) | {k.arg for k in node.keywords if k.arg}
            missing = [p for p in own if p not in given and defaults[names.index(p)] is None]
            unknown = [k.arg for k in node.keywords if k.arg and k.arg not in names]
            if missing or unknown:
                problems.append(f"self.{func.attr}() строка {node.lineno}: нет аргумента {missing or unknown}")
    return problems


class CallSiteSignatureTests(unittest.TestCase):
    def test_self_calls_match_their_signatures(self):
        problems = _find_problems(ast.parse(SOURCE.read_text(encoding="utf-8")))
        self.assertEqual(problems, [], "рассогласование аргументов:\n" + "\n".join(problems))

    def test_guard_catches_a_dropped_argument(self):
        tree = ast.parse(
            "class S:\n"
            "    def call(self, a, b, c, d, e, f=False):\n"
            "        self.call(a, b, c, d)\n"
        )
        self.assertTrue(_find_problems(tree))

    def test_guard_catches_an_unknown_keyword(self):
        tree = ast.parse(
            "class S:\n"
            "    def call(self, a):\n"
            "        self.call(a, listen_on_question=False)\n"
        )
        self.assertTrue(_find_problems(tree))


if __name__ == "__main__":
    unittest.main()

def _rust_arguments(text, start):
    """Split one Rust argument list, ignoring strings and nested expressions."""
    fields = []
    depth = 0
    token = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|[\[\](){},]')
    pos = start
    for m in token.finditer(text, start):
        value = m.group()
        if value[0] in '"/':
            continue
        if value in "([{":
            depth += 1
            continue
        elif value in ")]}":
            if depth:
                depth -= 1
                continue
        elif depth:
            continue
        else:
            assert value == ","
        field = text[pos:m.start()].strip()
        if field:
            fields.append(field)
        pos = m.end()
        if value != ",":
            return fields
    raise AssertionError("unfinished argument list")


def _rust_calls(text):
    matcher = re.compile(
        r'\bs\s*\.get\("self"\)\?\s*\.(?:m\(\s*"(\w+)"\s*,|attr\("(\w+)"\)\?\s*\.kw\()'
    )
    for match in matcher.finditer(text):
        method = match[1] or match[2]
        fields = _rust_arguments(text, match.end())
        if not fields or not fields[0].startswith("vec!["):
            continue  # Runtime argument expansion.
        args = _rust_arguments(fields[0], 5)
        keys = []
        if match[2]:
            assert fields[1].startswith("vec![")
            for pair in _rust_arguments(fields[1], 5):
                key = re.match(r'\(\s*"(\w*)"', pair)
                assert key, pair
                keys.append(key[1])
            if "" in keys:
                continue
        yield method, len(args), keys, text.count("\n", 0, match.start()) + 1


class NativeCallSiteTests(unittest.TestCase):
    def test_rust_calls_match_their_signatures(self):
        tree = ast.parse(SOURCE.read_text())
        source = SOURCE.parents[1] / "rust/bridge-compat/src/uniproxy.rs"
        calls = list(_rust_calls(source.read_text()))
        self.assertGreater(sum(m == "_speak_sentences" for m, *_ in calls), 20)
        problems = []
        for cls in (n for n in tree.body if isinstance(n, ast.ClassDef)):
            methods = {f.name: f.args for f in cls.body if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef))}
            for name, count, keys, line in calls:
                if name not in methods:
                    continue
                sig = methods[name]
                positional = [a.arg for a in sig.posonlyargs + sig.args]
                if not positional or positional[0] != "self":
                    continue
                required = set(positional[1:len(positional) - len(sig.defaults)])
                required.update(a.arg for a, default in zip(sig.kwonlyargs, sig.kw_defaults) if default is None)
                given = set(positional[1:1 + count]) | set(keys)
                if (required - given or (count >= len(positional) and not sig.vararg) or
                        (not sig.kwarg and set(keys) - set(positional) - {a.arg for a in sig.kwonlyargs})):
                    problems.append((name, line, required - given))
        self.assertEqual(problems, [])
