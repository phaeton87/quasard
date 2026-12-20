"""Offline relevance for already authorised, current auto-memories of one speaker.

No DB, model or cache. A recommendation may use a related interest, but an
explicit lookup must cover the named subject. Neither API authorises edits.
"""

from __future__ import annotations

import re

from .memory import _stem, normalize, tokens


# Full word forms only. Avoid conflating e.g. «цветы» with «любимый цвет».
def _aliases(*groups, stem=False):
    result = {}
    for group in groups:
        first, *others = group.split()
        for word in others:
            if stem:
                result[_stem(word)] = _stem(first)
            else:
                result[word] = first
    return result


_FORMS = _aliases(
    "чай чаю чая чае чаем",
    "цветок цветы цветов цветами цветах цветам цветочки",
    "пес пса псу псом псе",
    "котенок котенка котенку котенком котенке",
)
_SYNONYMS = _aliases(
    "кино фильм кинофильм",
    "хоррор ужасы ужастик",
    "фантастика фантастический",
    "полка полок полочка",
    "путешествие путешествием поездка поездок",
    "отпуск отдых отдыха каникулы",
    "плавание плаванием",
    "машина автомобиль авто",
    "хобби увлечение увлечением",
    "собака пес",
    stem=True,
)


def _root(word):
    stem = _stem(_FORMS.get(word, word))
    return _SYNONYMS.get(stem, stem)


def _roots(phrase):
    return frozenset(map(_root, tokens(phrase)))


# Expand only a general request for a recommendation, never an arbitrary
# sentence containing a verb like «посмотреть» or «приготовить».
_THEMES = {
    "watch": _roots("кино сериал мультфильм аниме фантастика фэнтези ужастик комедия боевик мелодрама триллер детектив драма"),
    "read": _roots("книга литература роман читать чтение фантастика фэнтези детектив"),
    "food": _roots(
        "блюдо еда кухня завтрак обед ужин мясо рыба курица говядина свинина овощи морепродукты грибы "
        "паста пицца суши роллы рис суп борщ салат сыр картошка картофель макароны пельмени плов блины острое сладкое "
        "лук чеснок оливки кинза брокколи гречка"
    ),
    "travel": _roots("отпуск путешествие море пляж горы поход туризм путешествовать путешествую отдыхать кемпинг"),
    "hobby": _roots(
        "хобби увлекаюсь занимаюсь интересуюсь фотография рыбалка плавание гитара велосипед шахматы рисование настолки спорт бег"
    ),
    "project": _roots("сделать собрать написать создать разработать обустроить построить смастерить реализовать повесить установить"),
}
_BOOKS = _roots("читать книга литература чтение роман")
_SCREEN = _roots("смотреть кино сериал мультфильм")
_REQUESTS = {
    "watch": (
        r"(?:(?:какой|какое|какие|хороший|интересный|новый) )?(?:фильм|кино|сериал|фильмы)(?: (?:мне )?посмотреть)?"
        r"|что (?:бы |мне |посоветуешь |интересного )?посмотреть(?: в кино| из фильмов)?"
    ),
    "read": r"(?:(?:какую|интересную) )?книгу(?: почитать)?|что почитать",
    "food": (
        r"что (?:бы |вкусного |посоветуешь )?(?:приготовить|сготовить|сварить|поесть|съесть|заказать)"
        r"(?: на (?:завтрак|обед|ужин)| к (?:завтраку|обеду|ужину))?|блюдо|рецепт"
    ),
    "travel": r"(?:где|как) (?:отдохнуть|провести отпуск)|куда (?:поехать|съездить|поехать отдыхать|отправиться)(?: в отпуск)?",
    "hobby": (
        r"чем (?:заняться|себя занять)(?: в свободное время)?|(?:какое )?хобби(?: выбрать| попробовать)?"
        r"|чем я увлекаюсь|какое у меня хобби|мои увлечения"
    ),
    "project": r"какой проект (?:продолжить|начать)|над чем (?:поработать|я работаю)|чем заняться по проекту",
}
_GENERAL = re.compile(
    r"(?:(?:алиса|а|ну|мне|подскажи|посоветуй|порекомендуй|подбери|предложи|пожалуйста) )*"
    r"(?:" + "|".join(f"(?P<{name}>{words})" for name, words in _REQUESTS.items()) + r")"
    r"(?: (?:сегодня|завтра|вечером|летом|зимой|на выходных|на вечер|сейчас|пожалуйста))*"
)
_FILLERS = frozenset("моем моему моим моими нашими своих свой своего своей чем чьим кого ком".split())
_ADVICE = frozenset(
    """алиса посоветуй посоветуешь порекомендуй предложи помоги стоит лучше сделать приготовить готовить сварить
    заварить заваривать выбрать подобрать позаботиться занять развлечь играть кормить покормить ухаживать зовут
    назвать подарить придумать развить реализовать продолжить закончить построить собрать начать искать купить
    посмотреть почитать вкусно рецепт сегодня завтра вечером сейчас интересного нового попробовать хочу по поводу
    такой такая такое известно правильно""".split()
)
_WEAK = _roots(
    "любимый любить люблю предпочитаю нравится решил планирую умею занимаюсь увлекаюсь сделать хочу время день "
    "вечер год месяц место вопрос очень больше меньше лучше нибудь любой самый разные обычно часто без не"
)


def _related(theme, row, roots):
    if theme == "project":
        return _root("проект") in roots or row["kind"] in ("idea", "decision") and bool(roots & _THEMES[theme])
    if theme in ("watch", "read", "food") and row["kind"] != "preference":
        return False
    if theme == "watch" and roots & _BOOKS and not roots & _SCREEN:
        return False
    if theme == "read" and roots & _SCREEN and not roots & _BOOKS:
        return False
    return bool(roots & _THEMES[theme])


def _negated(text):
    return {(marker, _root(noun)) for marker, noun in re.findall(r"\b(без|не) ([а-яa-z0-9]+)", normalize(text))}


def _lookup(rows, text, limit, *, explicit):
    if not rows or not text or limit <= 0:
        return []
    words = set(tokens(text)) - _FILLERS
    general = None if explicit else _GENERAL.fullmatch(normalize(text))
    if not explicit:
        words -= _ADVICE
    subject = {_root(word) for word in words}
    if not general and not any(root not in _WEAK and not root.isdecimal() for root in subject):
        return []

    negated = _negated(text) if {"не", "без"} & words else set()
    candidates = []
    for row in rows:
        if row["device"] != rows[0]["device"]:
            return []  # The caller must resolve the speaker before selection.
        raw = row["text"]
        if not raw:
            continue
        if general:
            if not _related(general.lastgroup, row, _roots(raw)):
                continue
            score = 1
        else:
            source = set(tokens(raw))
            roots = {_root(word) for word in source}
            if not explicit and row["kind"] in ("idea", "decision") and roots & _THEMES["project"]:
                roots.add(_root("проект"))
            if not subject <= roots:
                continue
            # A bare «кофе» may retrieve «без сахара». A specific request
            # for «кофе с сахаром» must not reverse that constraint.
            if {"не", "без"} & source:
                excluded = _negated(raw)
                if not negated <= excluded or any(noun in subject for _, noun in excluded - negated):
                    continue
            score = 2 + len(words & source)
        candidates.append((score, row))
    candidates.sort(key=lambda item: (item[0], item[1]["created"], item[1]["id"]), reverse=True)
    return [row for _, row in candidates[:limit]]


def select(rows: list[dict], text: str, *, limit=3) -> list[dict]:
    """Relevant material for a new utterance, including general recommendation requests."""
    return _lookup(rows, text, limit, explicit=False)


def matches(rows: list[dict], topic: str, *, limit=10) -> list[dict]:
    """Read-only search for a named subject. Never infer matches from an unrelated shared category."""
    return _lookup(rows, topic, limit, explicit=True)


# Movie preferences are applied only to lists of suggestions. A combined tag
# such as "Sci-Fi & Fantasy" can match either explicit genre in the catalogue.
_GENRES = {
    alias: canonical
    for canonical, aliases in (
        ("science fiction", "sci-fi|sci fi|science-fiction|фантастика|научная фантастика"),
        ("horror", "ужасы|хоррор|ужастики|фильмы ужасов"),
        ("comedy", "комедии|комедия"),
        ("drama", "драмы|драма"),
        ("action", "боевики|боевик|экшн"),
        ("animation", "мультфильмы|мультфильм|анимация|мультики"),
        ("thriller", "триллеры|триллер"),
        ("mystery", "детективы|детектив"),
        ("adventure", "приключения"),
        ("fantasy", "фэнтези|фентези"),
        ("romance", "мелодрамы|мелодрама"),
        ("anime", "аниме"),
        ("history", "история|исторические фильмы"),
        ("documentary", "документальный|документальные фильмы"),
    )
    for alias in (canonical, *aliases.split("|"))
}


def _genres(item):
    tags = item.get("Genres") or ()
    if isinstance(tags, str):
        tags = (tags,)
    return {genre for tag in tags if isinstance(tag, str) for name in tag.lower().split(" & ") if (genre := _GENRES.get(name.strip()))}


def ranked_movies(items, rows, *, requested=""):
    """Stable partition by stated genre preferences after manual title exclusions."""
    if requested:
        genre = _GENRES.get(requested.lower())
        return [item for item in items if genre in _genres(item)]
    from .auto_extract import movie_preference

    good, bad = set(), set()
    for row in rows:
        if row["kind"] == "preference" and (taste := movie_preference(row["text"])):
            if genre := _GENRES.get(taste[0]):
                (good if taste[1] else bad).add(genre)
    if not good and not bad:
        return items
    preferred, neutral = [], []
    for item in items:
        genres = _genres(item)
        if not genres & bad:
            (preferred if genres & good else neutral).append(item)
    return preferred + neutral
