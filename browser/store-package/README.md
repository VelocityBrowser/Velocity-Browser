# Microsoft Store edition — preparation only

This branch does not publish an app, submit to Partner Center, or trigger a public GitHub release. The validation package uses a deliberately invalid-for-submission identity. Microsoft signs accepted MSIX submissions; this does not sign separate GitHub executables.

## Owner setup (free)
1. Start at https://storedeveloper.microsoft.com/ and choose the account type that correctly represents your project. Complete Microsoft's identity verification and review its agreement yourself.
2. In Partner Center Apps and games, reserve **Velocity Browser** if available.
3. Open the new product's Product identity page. Copy its exact Package/Identity/Name, Package/Identity/Publisher, reserved display name, and Package/Properties/PublisherDisplayName. Do not send credentials, ID documents, or signing secrets.
4. For a final package, pass those four values to BUILD-MSIX.ps1 on Windows or configure the four VELOCITY_STORE_* GitHub repository variables shown in the script. Build using the real identity, not -ValidationOnly. The workflow is not automatically submitted; if the workflow is not yet on the default branch, set VELOCITY_STORE_BUILD_SUBMISSION=true only after the four exact identity fields are set, then trigger a new preview branch build (or run the script locally).
5. Submit the resulting unsigned MSIX through Partner Center after reviewing the listing and certification requirements. Store signing occurs only after acceptance.

## Preview limitations / tests before submitting
- The Store variant uses Microsoft Store updates; the ordinary standalone executable keeps its normal updater. The Store package never executes that updater.
- Default-browser registration is temporarily unavailable for the Store preview until native packaged protocol registration is implemented and validated. The standalone edition is unchanged.
- Uses existing local-profile and WebView2 support. Test a fresh install on Windows 11 and Windows 10 (build 19041 or newer), browser startup, existing profiles, downloads, extensions, CAD, wallpaper playback, uninstall, and an upgrade. Package virtualization can affect profile data; do not assume the standalone profile migrates.
- Verify that the up-to-date WebView2 Evergreen Runtime is present. Review Microsoft's Store browser engine and security policies, including extension installation, network behavior, and restricted full trust capability. The package's full trust is required for the Rust desktop browser shell.
- Review the current privacy notice with the owner and make it accurately reflect the Store edition, current services and extension behavior; provide the public privacy/support URLs in the listing. Confirm licence/third-party asset permissions and supply required notices.
- Run the Windows App Certification Kit and resolve all errors. Microsoft makes the ultimate acceptance decision. No production signing or certification is claimed.

Microsoft docs: https://learn.microsoft.com/windows/apps/publish/store-readiness-checklist and https://learn.microsoft.com/windows/apps/publish/store-policies.
