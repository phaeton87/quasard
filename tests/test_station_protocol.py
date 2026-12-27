"""Protocol fixtures never open a connection to the station."""
import json
from types import SimpleNamespace
from unittest.mock import AsyncMock, Mock
import unittest

from alice_server import aliceapi as a, protocol as p, audio
from alice_server.uniproxy import UniproxySession


class StationFrames(unittest.IsolatedAsyncioTestCase):
    async def test_request_stat_reaches_outbox_before_ack(self):
        s = UniproxySession.__new__(UniproxySession)
        s.device_id, s.proto = "station", False
        s._log_traffic = Mock()
        s._note_player_state = Mock()
        s.svc = SimpleNamespace(assistant=Mock(), music=Mock())
        s.send_json = AsyncMock()
        for body, expected in (({"RequestMessageId": "req"}, "req"), ({}, "ref")):
            event = {"Header": {"MessageId": "stat", "RefMessageId": "ref"},
                     "RequestStat": {**body, "Timestamps": {"OnSoundPlayerBeginTime": "50"}}}
            await s._on_binary(a.encode_client({"Event": event}))
            s.svc.assistant.receipt.assert_called_with("station", expected, {"onSoundPlayerBeginTime": "50"})
            h = s.send_json.await_args.args[0]["directive"]["header"]
            self.assertEqual((h["name"], h["refMessageId"]), ("RequestStatAck", "stat"))
        self.assertEqual(s.svc.assistant.receipt.call_count, 2)

    def test_input(self):
        for name in ("VoiceInput", "TextInput"):
            ev = {"Header": {"MessageId": "message", "StreamId": 1},
                  name: {"Header": {"RequestId": "q", "SequenceNumber": 3},
                         "Request": {"Event": {"Text": "проверка", "Type": "text_input"}}}}
            wire = a.encode_client({"Event": ev})
            self.assertEqual(a.from_station(wire), a.client_to_json(a.decode_client(wire)))
            event = a.from_station(wire)["event"]
            self.assertEqual(event["header"]["streamId"], 1)
            self.assertEqual(event["payload"]["header"]["request_id"], "q")
            self.assertEqual(event["payload"]["request"]["event"]["text"], "проверка")
        for control, reason in [({"SpotterEnd": {}}, 0), ({"Close": {"Reason": "CANCEL"}}, 7)]:
            wire = a.encode_client({"StreamControl": {"StreamId": 3, **control}})
            self.assertEqual(a.from_station(wire), a.client_to_json(a.decode_client(wire)))
            sc = a.from_station(wire)["streamcontrol"]
            self.assertEqual((sc["streamId"], sc["reason"]), (3, reason))

    def test_mixed_station_events(self):
        import base64
        from google.protobuf import json_format
        _, cls = a._classes()
        for kind in ("VoiceInput", "TextInput"):
            example = cls()
            state = getattr(example.Event, kind).Request.DeviceState
            json_format.ParseDict({"AudioPlayer": {"PlayerState": "Playing"}}, state)
            for data in (base64.b64encode(state.SerializeToString()).decode(), "AQI="):
                request = {"DeviceStateRaw": data, "Event": {"Type": "server_action", "Name": "callback"}}
                wire = a.encode_client({"Event": {kind: {"Request": request}}})
                self.assertEqual(a.from_station(wire), a.client_to_json(a.decode_client(wire)))
        for kind in ("SynchronizeStateRequest", "LogSpotter", "Ack", "Ping", "CancelRequest"):
            wire = a.encode_client({"Event": {kind: {}}})
            self.assertEqual(a.from_station(wire), a.client_to_json(a.decode_client(wire)))
        self.assertIsNone(a.to_station(p.directive("Test", "Unsupported", {})))

    def test_server_interoperability(self):
        from google.protobuf import json_format
        server, _ = a._classes()
        for msg in [p.sync_state_response("m", "s"), p.push_notify("m"), p.input_start_ack("m"),
                    p.asr_result("m", "пример", 1, True, 900), p.tts_speak("m", 2),
                    p.vins_response("m", "req", "s", 1, "ответ", should_listen=True,
                                    directives=[p.client_action("playback_pause")]),
                    p.spotter_validation("m", "device", False), p.spotter_validation("m", "device"),
                    p.stream_control(3, reason=8), p.stream_control(2), p.directive("Log", "RequestStatAck", {}, ref="m")]:
            data = a.server_to_proto(msg)
            expected = json_format.ParseDict(data, server(), ignore_unknown_fields=True)
            raw = a.to_station(msg)
            self.assertEqual(server.FromString(a.encode_server(data)[4:]), expected)
            self.assertEqual(raw[:4], b"AAPI")
            self.assertEqual(server.FromString(raw[4:]), expected)
            reference = json_format.MessageToDict(expected, preserving_proto_field_name=True)
            self.assertEqual(a.decode_server(a.MAGIC + expected.SerializeToString()), reference)
            json.dumps(reference)

    def test_split_packets_and_stream_ids(self):
        def page(lacing, body):
            return b"OggS" + bytes(22) + bytes([len(lacing), *lacing]) + body
        a1 = page([255], b"a" * 255)
        a2 = page([1, 3, 0], b"bcde")
        for chunk in (1, 5, 27, 128, 999):
            demux = audio.OggDemuxer()
            stream = a1 + a2
            actual = [pkt for pos in range(0, len(stream), chunk) for pkt in demux.feed(stream[pos:pos + chunk])]
            self.assertEqual(actual, [b"a" * 255 + b"b", b"cde", b""])
        self.assertEqual(audio.split_ogg_pages(a1 + a2, 1), [a1, a2])
        for sid in (0, 1, 2, 0xffffffff):
            self.assertEqual(audio.parse_stream_frame(audio.frame_stream(sid, a1)), (sid, a1))
