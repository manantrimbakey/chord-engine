import unittest

from chord_engine import theory


def roots(chords):
    return [theory.NOTES[c[0] % 12] for c in chords]


class TheoryTest(unittest.TestCase):
    def test_c_major_falling(self):
        self.assertEqual(roots(theory.diatonic(0, "major", "falling", False)),
                         ["C", "F", "B", "E", "A", "D", "G"])

    def test_rising(self):
        self.assertEqual(roots(theory.diatonic(0, "major", "rising", False)),
                         ["C", "G", "D", "A", "E", "B", "F"])

    def test_chromatic_visits_all_keys(self):
        self.assertEqual(len(set(roots(theory.chromatic(0, "falling", True)))), 12)

    def test_upper_voices_stay_in_one_octave(self):
        for chord in theory.diatonic(7, "minor", "falling", True):
            self.assertTrue(all(54 <= n <= 65 for n in chord[1:]))

    def test_flat_names(self):
        self.assertEqual(theory.key_number("Bb"), 10)


if __name__ == "__main__":
    unittest.main()
