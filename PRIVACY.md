# Velocity privacy notice (draft for maintainer review)

Velocity is a Windows browser shell using Microsoft WebView2. Browsing requests go to the websites and services you choose; their own privacy practices apply. Microsoft WebView2 also operates under Microsoft's privacy practices (https://privacy.microsoft.com/privacystatement).

## Local data

Velocity stores browser preferences, tabs, bookmarks, browsing history and profile information on the local computer. Imported passwords handled by Velocity's experimental vault use Windows Credential Manager; WebView2 also has its own password and autofill features. Importing bookmarks, history or user-exported passwords is an explicit user action. The browser is experimental and has not undergone a security or privacy audit.

Local wallpapers and custom shortcut logos are copied into the local profile as resized raster images. Website icons are obtained from WebView2 and a bounded cache of site origins and favicon images is kept locally. No external favicon lookup service is used. Clearing Velocity's saved history also clears its persisted favicon cache.

## Network connections

- Update checks contact GitHub's release API at launch and periodically. With automatic updates enabled, release assets are downloaded and applied. Turning automatic updates off disables automatic downloading and installation, not all checks.
- Online search suggestions, when enabled, send eligible typed search text to Google's suggestion service. This can be disabled in settings.
- Filter-list refreshes contact EasyList and EasyPrivacy automatically at startup and periodically; the current refresh worker does not have a separate network opt-out. The blocking settings control filtering rather than all list-download requests.
- Extension downloads and website requests contact the respective external services. Other runtime connections may be made by WebView2.

Relevant external policies: [Microsoft](https://privacy.microsoft.com/privacystatement), [Google](https://policies.google.com/privacy), [GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement), [EasyList](https://easylist.to/).

## Uninstallation and review

For legacy installed copies, Velocity can be uninstalled using Windows Installed Apps. For standalone copies, close Velocity and delete the executable and any shortcuts you created. Local profile data may remain; back up anything you want to keep before deleting it. This draft is not a declaration that all SignPath privacy conditions are met. Before application, the maintainer must verify the actual network behaviour, disclose it before first use and supply any required opt-out controls.

Questions: contact the VelocityBrowser repository maintainer; never include passwords or other sensitive browser data in public reports.
