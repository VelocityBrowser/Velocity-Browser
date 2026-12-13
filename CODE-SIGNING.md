# Velocity — public code signing

The optional Azure Artifact Signing release pipeline signs Velocity.exe, packages the signed executable into the installer, signs Velocity-Setup.exe, and verifies both timestamped signatures before publication. It uses GitHub OIDC rather than a stored signing key or Azure client secret. Pull request builds remain unsigned and have no signing access.

## Eligibility and prerequisites

Microsoft's Public Trust service supports eligible UK organisations, but individual developers must be located in the United States or Canada. A UK individual developer should instead obtain a publicly trusted code-signing certificate from a CA that supports their identity and region. Do not pay for Azure solely for this workflow before confirming eligibility. Azure requires a paid eligible subscription. A valid signature identifies the publisher; SmartScreen reputation and other Windows policies can still produce warnings.

## Configure Azure (eligible publishers only)

1. Follow https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart to create an Artifact Signing account, complete identity validation and create a Public Trust certificate profile. Record the account endpoint, account name and profile name.
2. Create a Microsoft Entra application and service principal. Configure a GitHub federated credential restricted to repository VelocityBrowser/Velocity-Browser, entity type Branch, branch main, audience api://AzureADTokenExchange. The subject must be repo:VelocityBrowser/Velocity-Browser:ref:refs/heads/main.
3. Assign the service principal the Artifact Signing Certificate Profile Signer role on the required signing account (or certificate profile where supported). Do not assign broad Contributor or Owner permissions.
4. In repository Settings > Secrets and variables > Actions, add these repository secrets:
   - AZURE_CLIENT_ID
   - AZURE_TENANT_ID
   - AZURE_SUBSCRIPTION_ID
5. Add repository variables AZURE_SIGNING_ENDPOINT, AZURE_SIGNING_ACCOUNT and AZURE_SIGNING_PROFILE with the actual values from Azure. Once all prerequisites are complete, set VELOCITY_SIGNING_ENABLED to true (lowercase).
6. Protect main from unreviewed pushes. Merge the signing workflow, then increment the browser version and release notes for a new release. The release job signs only on main after the build succeeds. When enabled, a signing or signature-verification failure blocks publication rather than falling back to unsigned assets. Previously published versions are never overwritten.

See https://github.com/Azure/artifact-signing-action/blob/main/docs/OIDC.md for Microsoft’s federated credential instructions.

## Updater and verification

The updater retains Windows internet-origin markings, size and SHA-256 checks. Do not disable Windows warnings or set a leaf certificate fingerprint for Azure Artifact Signing: Microsoft rotates its short-lived certificates frequently. Existing optional VELOCITY_UPDATE_SIGNER_SHA256 is intended for a fixed certificate and is not configured by this pipeline. Windows verifies Authenticode normally. The current updater still relies on GitHub release metadata for update integrity; a separate durable publisher identity verification policy would be needed to enforce signer continuity across Azure certificate rotations.

After the first new signed release, inspect both executables using Properties > Digital Signatures or Get-AuthenticodeSignature. Test an upgrade from the previous unsigned release and a later signed release on a clean Windows machine. Signatures do not retroactively change installed unsigned versions.

Signing is disabled until explicitly configured. This workflow-only change does not increment the browser version or republish the current version.
