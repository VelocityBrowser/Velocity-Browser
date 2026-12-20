"""Submit only a verified, newer Velocity x64 Store package. Never deletes a draft."""
import argparse
import copy
import json
import os
import re
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path
from xml.etree import ElementTree

PRODUCT = "9PKZ5DK1JN42"
IDENTITY = "VelocityBrowser.VelocityBrowser"
PUBLISHER = "CN=4A5FE889-89AA-4D03-82FB-A99B3A4DAF8C"
BASE = "https://manage.devcenter.microsoft.com/v1.0/my"
APP = f"/applications/{PRODUCT}"
NS = {"p": "http://schemas.microsoft.com/appx/manifest/foundation/windows10"}

class Stop(Exception):
    pass

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

def request(url, method, data=None, headers=None, expect_json=True):
    try:
        req = urllib.request.Request(url, method=method, data=data, headers=headers or {})
        with urllib.request.build_opener(NoRedirect()).open(req, timeout=180) as response:
            raw = response.read()
        return json.loads(raw) if expect_json and raw else None
    except urllib.error.HTTPError as exc:
        # Never print request URLs, response bodies, tokens, or SAS credentials.
        raise Stop(f"{method} request rejected (HTTP {exc.code}); inspect Partner Center before retrying.") from None
    except (urllib.error.URLError, TimeoutError, OSError, ValueError):
        raise Stop(f"{method} request failed or returned invalid data; check connectivity and submission status.") from None

def version(s):
    if not isinstance(s, str) or not re.fullmatch(r"\d+\.\d+\.\d+\.\d+", s):
        raise Stop("Unexpected package version.")
    result = tuple(map(int, s.split(".")))
    if any(x > 65535 for x in result):
        raise Stop("Package version out of range.")
    return result

def verify_package(path, expected):
    if path.name != f"Velocity-Submission-{expected}-x64.msix":
        raise Stop("Unexpected Store package filename.")
    with zipfile.ZipFile(path) as archive:
        root = ElementTree.fromstring(archive.read("AppxManifest.xml"))
        identity = root.find("p:Identity", NS)
    if identity is None or identity.attrib != {**identity.attrib, "Name": IDENTITY,
            "Publisher": PUBLISHER, "Version": expected, "ProcessorArchitecture": "x64"}:
        raise Stop("MSIX identity, publisher, architecture, or version does not match Velocity.")
    if version(expected)[-1] != 0:
        raise Stop("The Store revision must be zero.")

def get_token():
    keys = ("AZURE_AD_TENANT_ID", "AZURE_AD_APPLICATION_CLIENT_ID", "AZURE_AD_APPLICATION_SECRET")
    vals = [os.environ.get(k, "") for k in keys]
    if not all(vals) or not all(re.fullmatch(r"[0-9a-fA-F-]{36}", v) for v in vals[:2]):
        raise Stop("Set all three Microsoft submission credentials in GitHub Secrets.")
    tenant, client, secret = vals
    result = request(f"https://login.microsoftonline.com/{tenant}/oauth2/token", "POST",
        urllib.parse.urlencode({"grant_type": "client_credentials", "client_id": client,
        "client_secret": secret, "resource": "https://manage.devcenter.microsoft.com"}).encode(),
        {"Content-Type":"application/x-www-form-urlencoded"})
    token = (result or {}).get("access_token")
    if not token:
        raise Stop("Microsoft did not return an access token.")
    return token

def api(token, method, path, body=None):
    data = None if body is None else json.dumps(body, ensure_ascii=False).encode("utf-8")
    return request(BASE + path, method, data,
        {"Authorization": "Bearer " + token, "Content-Type": "application/json"})

def check_app(app):
    if app.get("id") != PRODUCT or app.get("packageIdentityName") != IDENTITY or app.get("publisherName") != PUBLISHER:
        raise Stop("Partner Center returned an unexpected application identity.")
    if (app.get("pendingApplicationSubmission") or {}).get("id"):
        raise Stop("A Store submission is already in progress. Leave it intact; retry after it finishes.")
    published = (app.get("lastPublishedApplicationSubmission") or {}).get("id")
    if not published or not re.fullmatch(r"\d+", published):
        raise Stop("No published Store submission was found.")
    return published

def previous_x64(submission):
    packages = [p for p in submission.get("applicationPackages", []) if str(p.get("architecture", "")).lower() == "x64"]
    if len(packages) != 1:
        raise Stop("Expected exactly one existing x64 package. Review packages manually.")
    previous = packages[0]
    if previous.get("fileStatus") != "Uploaded":
        raise Stop("Existing x64 package is not in the expected uploaded state.")
    version(previous.get("version"))
    return previous

def update_payload(clone, old_version, new_name, notes):
    result = copy.deepcopy(clone)
    old = previous_x64(result)
    if old["version"] != old_version:
        raise Stop("Published package changed after preflight; stop for review.")
    old["fileStatus"] = "PendingDelete"
    result["applicationPackages"].append({"fileName": new_name, "fileStatus": "PendingUpload",
        "minimumDirectXVersion": old.get("minimumDirectXVersion", "None"),
        "minimumSystemRam": old.get("minimumSystemRam", "None")})
    # Preserve pricing, availability, age ratings, descriptions, images, and other architectures.
    result["targetPublishMode"] = "Immediate"
    for language, listing in result.get("listings", {}).items():
        if language.lower().startswith("en-") and isinstance(listing.get("baseListing"), dict):
            listing["baseListing"]["releaseNotes"] = notes
    return result

def run(path, expected, notes_path, check_only):
    verify_package(path, expected)
    token = get_token()
    app = api(token, "GET", APP)
    published_id = check_app(app)
    published = api(token, "GET", APP + "/submissions/" + published_id)
    old = previous_x64(published)["version"]
    if version(expected) == version(old):
        print("This version is already published in the Store; nothing to do.")
        return
    if version(expected) < version(old):
        raise Stop("Refusing to submit an older version.")
    if check_only:
        print(f"Credentials and current Store package validated: {old} -> {expected}. No submission created.")
        return
    notes = notes_path.read_text(encoding="utf-8").strip()
    if not notes or len(notes) > 1500:
        raise Stop("Release notes are empty or too long for the Store automation.")
    # No DELETE operation and no use of an existing pending draft. If create fails,
    # a concurrent/manual submission remains untouched.
    if check_app(api(token, "GET", APP)) != published_id:
        raise Stop("Published submission changed since preflight.")
    clone = api(token, "POST", APP + "/submissions")
    sid = str(clone.get("id", ""))
    if not re.fullmatch(r"\d+", sid):
        raise Stop("No valid identifier returned for the new submission.")
    print(f"Created Store submission {sid}; any failure from here requires reviewing that submission.")
    target = APP + "/submissions/" + sid
    upload = clone.get("fileUploadUrl", "")
    url = urllib.parse.urlparse(upload)
    if url.scheme != "https" or not url.hostname or not url.hostname.endswith(".blob.core.windows.net") or url.username or not url.query:
        raise Stop("Unexpected Microsoft package upload location.")
    payload = update_payload(clone, old, path.name, notes)
    api(token, "PUT", target, payload)
    with tempfile.TemporaryDirectory() as temp:
        archive_path = Path(temp) / "submission.zip"
        with zipfile.ZipFile(archive_path, "w", zipfile.ZIP_STORED) as archive:
            archive.write(path, path.name)
        request(upload, "PUT", archive_path.read_bytes(),
            {"x-ms-blob-type": "BlockBlob", "Content-Type": "application/zip"}, False)
    api(token, "POST", target + "/commit")
    for _ in range(18):
        state = (api(token, "GET", target + "/status") or {}).get("status")
        if state in {"PreProcessing", "Certification", "PendingPublication", "Publishing", "Published", "Release"}:
            print(f"Store submission accepted for processing: {state}. Microsoft certification still applies.")
            return
        if state != "CommitStarted":
            raise Stop("Unexpected submission status after commit; inspect Partner Center.")
        time.sleep(10)
    raise Stop("Microsoft has not confirmed commit processing yet; check the existing submission before retrying.")

if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("package", type=Path)
    cli.add_argument("version")
    cli.add_argument("notes", type=Path)
    cli.add_argument("--check-only", action="store_true")
    args = cli.parse_args()
    try:
        run(args.package, args.version, args.notes, args.check_only)
    except (Stop, KeyError, TypeError, zipfile.BadZipFile, ElementTree.ParseError, OSError) as error:
        # Only controlled Stop messages are safe to print; malformed JSON may include secrets.
        print(f"Store automation stopped: {error}" if isinstance(error, Stop) else "Store automation stopped on invalid package or response.")
        raise SystemExit(1)
