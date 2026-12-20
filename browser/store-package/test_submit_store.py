import copy
import unittest
from submit_store import check_app, previous_x64, update_payload, version, Stop, PRODUCT, IDENTITY, PUBLISHER

class StoreTests(unittest.TestCase):
    def app(self):
        return {"id": PRODUCT, "packageIdentityName": IDENTITY, "publisherName": PUBLISHER,
            "lastPublishedApplicationSubmission":{"id":"123"}, "pendingApplicationSubmission":None}
    def submission(self):
        return {"pricing":{"priceId":"Free"}, "listings":{"en-gb":{"baseListing":{"description":"Keep me","releaseNotes":"Old"}}},
            "applicationPackages":[{"architecture":"X64","version":"0.2.60.0","fileName":"old.msix","fileStatus":"Uploaded"},
                                  {"architecture":"ARM64","version":"0.2.60.0","fileName":"arm.msix","fileStatus":"Uploaded"}]}
    def test_pending_is_not_overwritten(self):
        app=self.app();self.assertEqual(check_app(app),"123")
        app["pendingApplicationSubmission"]={"id":"456"}
        with self.assertRaises(Stop): check_app(app)
    def test_identity_mismatch(self):
        app=self.app();app["publisherName"]="CN=Other"
        with self.assertRaises(Stop): check_app(app)
    def test_no_published_submission(self):
        app=self.app();app["lastPublishedApplicationSubmission"]=None
        with self.assertRaises(Stop): check_app(app)
    def test_package_version(self):
        self.assertGreater(version("0.2.61.0"),version("0.2.60.0"))
        for bad in ("0.2.61", "0.2.65536.0", "bogus"):
            with self.assertRaises(Stop): version(bad)
    def test_only_replaces_x64_and_notes(self):
        original=self.submission();before=copy.deepcopy(original)
        changed=update_payload(original,"0.2.60.0","new.msix","Live wallpaper fix")
        self.assertEqual(original,before)
        self.assertEqual(changed["applicationPackages"][0]["fileStatus"],"PendingDelete")
        self.assertEqual(changed["applicationPackages"][1],before["applicationPackages"][1])
        self.assertEqual(changed["applicationPackages"][2]["fileStatus"],"PendingUpload")
        self.assertEqual(changed["pricing"],before["pricing"])
        self.assertEqual(changed["listings"]["en-gb"]["baseListing"]["description"],"Keep me")
        self.assertEqual(changed["listings"]["en-gb"]["baseListing"]["releaseNotes"],"Live wallpaper fix")
    def test_changed_or_ambiguous_package_stops(self):
        original=self.submission()
        with self.assertRaises(Stop): update_payload(original,"0.2.1.0","x","notes")
        original["applicationPackages"].append(copy.deepcopy(original["applicationPackages"][0]))
        with self.assertRaises(Stop): previous_x64(original)

if __name__ == "__main__":
    unittest.main()
