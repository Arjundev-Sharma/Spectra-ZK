import os
import unittest
from main import generate_default_samples, redact_and_prove
from physics import verify_optical_physics

class TestSpectraZK(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        generate_default_samples()

    def test_1_authentic_category(self):
        rep = verify_optical_physics("real_photo.png", mode_hint="real")
        self.assertTrue(rep["is_authentic_3d_capture"])
        self.assertEqual(rep["category_code"], "AUTHENTIC_CAMERA_CAPTURE")
        _, _, proof_len = redact_and_prove("real_photo.png", "redacted_verified.png")
        self.assertEqual(proof_len, 1472)

    def test_2_ai_tampering_category(self):
        rep = verify_optical_physics("ai_edited.png", mode_hint="ai")
        self.assertFalse(rep["is_authentic_3d_capture"])
        self.assertEqual(rep["category_code"], "AI_GENERATED_OR_EDITED")

    def test_3_screen_recapture_tampering_category(self):
        rep = verify_optical_physics("screen_photo.png", mode_hint="screen")
        self.assertFalse(rep["is_authentic_3d_capture"])
        self.assertEqual(rep["category_code"], "SCREEN_RECAPTURE_SPOOF")

if __name__ == "__main__":
    unittest.main()