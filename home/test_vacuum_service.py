import unittest
from types import SimpleNamespace
from unittest.mock import AsyncMock, patch

from vacuum_service import CleanRequest, Controller


class VacuumTests(unittest.IsolatedAsyncioTestCase):
    def controller(self):
        properties = SimpleNamespace(
            maps=SimpleNamespace(refresh=AsyncMock(), current_map=0),
            rooms=SimpleNamespace(
                refresh=AsyncMock(), clean_segments=AsyncMock(),
                rooms=[SimpleNamespace(raw_name=name, segment_id=segment) for name, segment in (
                    ("Кабинет", 1), ("кухню", 2), ("Коридор1", 3),
                    ("спальню", 4), ("гостиную", 5), ("прихожую", 6),
                )],
            ),
            status=SimpleNamespace(
                refresh=AsyncMock(), set_cleaning_mode=AsyncMock(),
                current_cleaning_mode_name="vacuum", current_map=0,
            ),
        )
        controller = Controller()
        controller.device = SimpleNamespace(v1_properties=properties)
        return controller, properties

    async def test_unavailable_robot_recovers_without_restart_or_action(self):
        import vacuum_service as service

        controller, props = self.controller()
        device = controller.device
        device.product = SimpleNamespace(model=service.MODEL)
        device.name = "test"
        device.is_local_connected = True
        props.status.battery = 100
        props.status.state_name = "idle"
        props.status.refresh.side_effect = [TimeoutError(), None]
        manager = SimpleNamespace(get_devices=AsyncMock(return_value=[device]), close=AsyncMock())
        with patch.object(service, "controller", controller), patch.object(service, "ACCOUNT") as account, \
                patch.object(service, "create_device_manager", AsyncMock(return_value=manager)), \
                patch.object(service, "UserParams"), patch.object(service, "UserData"):
            account.read_text.return_value = '{"username":"test","user_data":{}}'
            async with service.lifespan(None):
                props.status.refresh.assert_not_called()
                with self.assertRaises(service.HTTPException) as err:
                    await service.status()
                self.assertEqual(err.exception.status_code, 503)
                self.assertEqual((await service.status())["rooms"]["кухня"], 2)
                props.rooms.clean_segments.assert_not_called()
                props.status.set_cleaning_mode.assert_not_called()
            manager.close.assert_awaited_once()

    async def test_room_ids_come_from_device_map(self):
        controller, properties = self.controller()
        for room, segment in (("кабинет", 1), ("кухня", 2), ("коридор", 3),
                              ("спальня", 4), ("гостиная", 5), ("прихожая", 6)):
            result = await controller.clean(CleanRequest(room=room, mode="vacuum"))
            self.assertEqual(result["segment_id"], segment)
            properties.rooms.clean_segments.assert_awaited_with([segment])

    async def test_cleaning_does_not_depend_on_cloud_maps(self):
        controller, properties = self.controller()
        properties.maps.refresh = AsyncMock(side_effect=TimeoutError("Command timed out after 10.0s"))
        properties.status.current_map = 7

        result = await controller.clean(CleanRequest(room="кухня", mode="vacuum"))

        self.assertEqual(result["status"], "ok")
        self.assertEqual(result["segment_id"], 2)
        self.assertEqual(result["map"], 7)
        properties.maps.refresh.assert_not_called()
        properties.status.refresh.assert_awaited()
        properties.rooms.refresh.assert_awaited_once()
        properties.status.set_cleaning_mode.assert_awaited_once_with("vacuum")
        properties.rooms.clean_segments.assert_awaited_once_with([2])

    async def test_wet_mode_is_explicit(self):
        controller, properties = self.controller()
        properties.status.current_cleaning_mode_name = "mop"
        await controller.clean(CleanRequest(room="кухня", mode="mop"))
        properties.status.set_cleaning_mode.assert_awaited_once_with("mop")
        properties.rooms.clean_segments.assert_awaited_once_with([2])

    async def test_unconfirmed_mode_does_not_start_cleaning(self):
        controller, properties = self.controller()
        with self.assertRaises(ValueError):
            await controller.clean(CleanRequest(room="кухня", mode="mop"))
        properties.rooms.clean_segments.assert_not_called()

    async def test_missing_room_does_not_change_mode_or_clean(self):
        controller, properties = self.controller()
        properties.rooms.rooms = []
        with self.assertRaises(ValueError):
            await controller.clean(CleanRequest(room="коридор", mode="vacuum"))
        properties.status.set_cleaning_mode.assert_not_called()
        properties.rooms.clean_segments.assert_not_called()

    async def test_ambiguous_names_do_not_start_cleaning(self):
        controller, properties = self.controller()
        properties.rooms.rooms += [SimpleNamespace(raw_name="Коридор2", segment_id=9)]
        with self.assertRaises(ValueError):
            await controller.clean(CleanRequest(room="коридор", mode="vacuum"))
        properties.rooms.clean_segments.assert_not_called()


if __name__ == "__main__":
    unittest.main()
