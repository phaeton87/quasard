"""Two Rust HTTP/1 listeners, one ASGI application, model set and scheduler."""

from __future__ import annotations

import asyncio
import logging
import signal


async def serve(app, settings, cert, key, *, stop=None):
    from granian.constants import HTTPModes, Interfaces, SSLProtocols
    from granian.server.embed import Server

    # Keep the station's TLS 1.2 support and concurrent WS/streaming requests.
    # The embedded workers share the caller's asyncio loop. Neither worker owns
    # lifespan, otherwise there would be two independent shutdown sequences.
    options = dict(target=app, address=settings.host, interface=Interfaces.ASGINL,
                   http=HTTPModes.http1, log_enabled=False)
    servers = []
    if settings.https_port:
        if cert.is_file() and key.is_file():
            servers.append(Server(port=settings.https_port, ssl_cert=cert, ssl_key=key,
                                  ssl_protocol_min=SSLProtocols.tls12, **options))
        else:
            logging.warning("HTTPS отключён, проверьте %s и %s", cert, key)
    if settings.http_port:
        servers.append(Server(port=settings.http_port, **options))
    if not servers:
        raise SystemExit("Не настроен ни один порт")

    loop = asyncio.get_running_loop()
    signals = (signal.SIGTERM, signal.SIGINT) if stop is None else ()
    stop = stop or asyncio.Event()
    for sig in signals:
        loop.add_signal_handler(sig, stop.set)
    try:
        api = app.app
        async with api.router.lifespan_context(api):
            workers = [asyncio.create_task(server.serve()) for server in servers]
            shutdown = asyncio.create_task(stop.wait())
            try:
                done, _ = await asyncio.wait([*workers, shutdown], return_when=asyncio.FIRST_COMPLETED)
                for task in done:
                    if task is not shutdown:
                        task.result()
                        raise RuntimeError("HTTP listener stopped unexpectedly")
            finally:
                shutdown.cancel()
                # Close long-lived sockets while both Rust workers can still
                # deliver the close frame. Don't accept replacement sessions.
                api.state.closing = True
                try:
                    await asyncio.wait_for(api.state.svc.close_connections(), 5)
                finally:
                    for server in servers:
                        server.stop()
                    await asyncio.wait_for(asyncio.gather(*workers), 12)
    finally:
        for sig in signals:
            loop.remove_signal_handler(sig)
