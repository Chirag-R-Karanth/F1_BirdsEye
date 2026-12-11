import unittest
from unittest.mock import patch
import birdseye as b

class TestServer(unittest.TestCase):
    def test_range(self):
        self.assertEqual(b.positive_int("3", 1, 20), 3)
        for value in ["0", "21", "abc"]:
            with self.assertRaises(ValueError): b.positive_int(value, 1, 20)
    def test_time(self):
        self.assertEqual(b.timestamp("2023-01-01T00:00:00Z"), 1672531200)
        self.assertEqual(b.timestamp(b.iso(1672531200)), 1672531200)
    def test_health(self):
        self.assertTrue(b.api_data("/api/health", {})["ok"])
    def test_invalid_window(self):
        for args in [
            {"session_key": ["9161"]},
            {"session_key": ["9161"], "start": ["1"], "end": ["900"]},
            {"session_key": ["9161"], "start": ["5"], "end": ["4"]},
        ]:
            with self.assertRaises(ValueError): b.api_data("/api/location", args)
    def test_unknown_endpoint(self):
        with self.assertRaises(b.UpstreamError): b.api_data("/api/unknown", {})
    @patch.object(b, "cached_get", return_value=[])
    def test_driver_proxy(self, fetch):
        self.assertEqual(b.api_data("/api/drivers", {"session_key": ["9161"]}), [])
        fetch.assert_called_once_with("drivers", {"session_key": "9161"}, ttl=604800)
    @patch.object(b, "cached_get", return_value=[])
    def test_location_query(self, fetch):
        b.api_data("/api/location", {"session_key": ["9161"],"driver_number": ["55"],"start": ["1672531200"],"end": ["1672531220"]})
        params=fetch.call_args[0][1]
        self.assertEqual(params["driver_number"], "55")
        self.assertIn("date>",params)
        self.assertIn("date<",params)

if __name__=="__main__": unittest.main()
