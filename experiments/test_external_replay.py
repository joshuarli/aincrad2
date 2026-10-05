"""Exercise turns sent through the current external-controller protocol."""
import unittest

import external_replay


class ExternalReplayTests(unittest.TestCase):
    def test_travel_uses_numeric_location_ids_and_explicit_route_ties(self):
        observation = {"self": {"alive": True}, "run_end": None,
                       "here": {"routes": [{"to": 9, "minutes": 10},
                                           {"to": 3, "minutes": 10},
                                           {"to": 1, "minutes": 20}]}}
        self.assertEqual(external_replay.choose_turn(observation, 1),
                         {"acts": [], "action": {"travel": {"to": 3}}})


if __name__ == "__main__":
    unittest.main()
