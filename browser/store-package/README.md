# Velocity Microsoft Store delivery

The Store edition keeps the same package identity as the approved Microsoft Store listing and disables the separate GitHub executable updater. Package version is Cargo's version plus revision 0. The Windows build tests and validates the unsigned MSIX; Microsoft signs approved Store packages.

## One-time owner setup

1. In Partner Center, associate a Microsoft Entra tenant with the existing developer account. Register an Entra application dedicated to Velocity Store publishing and add it under Partner Center account settings → User management → Microsoft Entra applications with the required Manager role (limit product access to Velocity if available).
2. Create an Entra client secret. Store its **value**, not its ID, in GitHub. Never post credentials in issues, chat, source, release assets, or logs.
3. In GitHub repository settings, create an environment named `microsoft-store` for the main branch only. Add environment secrets `AZURE_AD_TENANT_ID`, `AZURE_AD_APPLICATION_CLIENT_ID`, and `AZURE_AD_APPLICATION_SECRET`. The first two are Entra tenant and application/client IDs.
4. Once this workflow is on main, GitHub Actions → Velocity Microsoft Store updates → Run workflow (main) → **check** builds the package and verifies access, the existing Store identity, whether there is a pending submission, and the version. It does not create or modify a submission.
5. Verify the check and confirm no manual submission is being edited. In repository Settings → Secrets and variables → Actions → Variables add `VELOCITY_STORE_AUTO_PUBLISH` with value `true`. Run the workflow with **submit** to send the current newer release; afterwards successful stable GitHub releases submit automatically. To stop new automatic submissions, remove the variable or set it to `false`.

## Safety and release behavior

- Pull requests build a Store MSIX artifact only; they do not authenticate to Partner Center. A successful workflow on main must have created the matching stable GitHub tag to trigger automatic submission. Manual check/submit must be from main with a published matching version.
- The updater verifies the package identity and version against the live Store product, refuses older versions, skips the same version, refuses pending submissions, replaces only the previous x64 package, and preserves the existing listing, pricing, availability, and other packages. English release notes come from RELEASE-NOTES.md.
- It never deletes an existing submission. If a Store update is already undergoing certification, the workflow stops. After that submission completes, run the latest stable release using the manual workflow. A failed API-created draft requires owner review; don't edit an API-created submission in Partner Center while trying to finish it using the API.
- Microsoft certification is still required; successful workflow submission is not equivalent to approval or Store publication. Inspect Partner Center for certification failures and for actual publishing status. The upload remains disabled until the owner explicitly sets the enable variable.
- Default browser registration remains unavailable in the Store edition (as previously disclosed). Store installs and upgrades should be tested on Windows.

Microsoft docs:
- https://learn.microsoft.com/windows/uwp/monetize/create-and-manage-submissions-using-windows-store-services
- https://learn.microsoft.com/windows/uwp/monetize/manage-app-submissions
- https://learn.microsoft.com/windows/apps/publish/msstore-dev-cli/github-actions
