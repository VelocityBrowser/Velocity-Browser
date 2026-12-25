# Code signing policy

Status: proposed policy for an application to SignPath Foundation. Velocity is not yet approved or signed by SignPath. Upon acceptance, the required acknowledgement will be: “Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).”

## Responsibilities

The repository maintainer, VelocityBrowser, is the proposed author, reviewer and release approver. The maintainer must confirm this role assignment before application. Contributions from other people must be reviewed before merging. All maintainers must enable multi-factor authentication for GitHub and SignPath. The approver must review and explicitly approve every production signing request.

Only Velocity's own Windows executable, compiled from reviewed source in this repository on GitHub-hosted runners, may be submitted. The pipeline must verify the resulting Authenticode signatures and timestamps before publishing. Do not sign arbitrary uploads or unrelated binaries.

## Privacy

See [Privacy notice](PRIVACY.md). Review and confirm the notice, third-party component licences, first-run disclosures and opt-out controls before applying. The current notice describes the known source-code behaviour, not a completed privacy or security audit.

## Application and configuration

1. Review the proposed MIT licence and confirm ownership or permission for all source and assets. Third-party components retain their own licences.
2. Check [SignPath's terms](https://signpath.org/terms) and [apply](https://signpath.org/apply). Approval is discretionary and requires an established, maintained, released, documented project. A licence alone is not sufficient.
3. Once approved, configure the GitHub trusted build system and project in SignPath, with manual approval for production signing and file metadata restrictions. Install the SignPath GitHub App if required by their configuration.
4. Configure the artifact configuration for a ZIP archive containing Velocity.exe. Validate the executable product name and version against SignPath's requirements. Use the assigned organisation ID, project slug, policy slug and artifact configuration slugs, not invented identifiers.
5. In GitHub Settings > Secrets and variables > Actions, store the SignPath submitter API token as SIGNPATH_API_TOKEN. Set variables SIGNPATH_ORGANIZATION_ID, SIGNPATH_PROJECT_SLUG, SIGNPATH_POLICY_SLUG and SIGNPATH_BROWSER_ARTIFACT_SLUG. Set `VELOCITY_UPDATE_SIGNER_SHA256` to the SHA-256 hash of the approved signing certificate's raw DER bytes (not the file hash or SHA-1 thumbprint). Set VELOCITY_SIGNPATH_ENABLED to true only after configuration and policy approval. Production signing verifies this fingerprint against the signed executable.
6. Test a new signed release on Windows, including both a fresh standalone launch and an in-place upgrade. Confirm the downloaded Velocity.exe retains its signature. Add the required acknowledgement and policy links to the project homepage and download/release pages when the service is active.

The signing pipeline is opt-in until credentials exist. It never disables Windows security warnings. SignPath Foundation would be the certificate publisher, not an individually named Velocity certificate. Windows reputation or policy warnings may still occur. GitHub-based update checks and checksums remain in place, but in-app installation is disabled unless the trusted certificate fingerprint is configured and the downloaded executable validates against it. Plan certificate renewal in advance: older builds will reject a different certificate. Microsoft Store installations continue to use Microsoft's update service.

The release pipeline also checks executable hashes before and after a Microsoft Defender custom scan, rejects unavailable scanning, detections and scan errors, and never runs the newly built program as part of that scan. A clean static scan is not a complete security audit, especially for a behavioral alert. Report any suspected false positive with the exact artifact to Microsoft Security Intelligence and hold affected releases until the investigation is resolved.

Security or signing concerns: use the repository's security reporting channel if available or contact the maintainer. Do not post credentials, browsing history or passwords in public issues.
