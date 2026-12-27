"""Adapt Rust continuations to the caller's asyncio task and generator protocol.

An event carries (0, result), (1, awaitable) or (2, stream item). Keep cancellation,
GeneratorExit and errors in the owning task so Rust cleanup can run before the
caller observes the failure. No background tasks or polling.
"""


async def wait(job):
    value = failure = None
    while True:
        kind, item = job.step(value, failure)
        if not kind:
            return item
        if kind != 1:
            raise RuntimeError("Unexpected stream item in coroutine")
        failure = None
        try:
            value = await item
        except BaseException as exc:
            value, failure = None, exc


def iterate(job):
    value = failure = None
    while True:
        kind, item = job.step(value, failure)
        if not kind:
            return item
        if kind != 2:
            raise RuntimeError("Unexpected awaitable in iterator")
        failure = None
        try:
            value = yield item
        except BaseException as exc:
            value, failure = None, exc
