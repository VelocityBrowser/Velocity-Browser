# Velocity v0.1.32

- Improved tab hit areas with separate Windows resize and drag regions.
- VelMods is now a private local video wallpaper library with category filtering, search, previews and import of declarative .velmods packs. Removed all previous generated artwork and built-in theme packs.
- Applying a VelMod takes priority over a saved custom image or GIF without deleting it. Deactivating the mod restores the original personal wallpaper. Choosing a new personal wallpaper pauses only the mod wallpaper.
- Live wallpaper videos are muted, use one active player, pause when the app is inactive, unload on other pages and can be switched to a static cover. Store cards use static covers; previews play only on demand.
- Select any accent using the colour wheel, brightness slider or hex code. Saving a colour or clicking away no longer closes the expanded picker.

### Live shared VelMods catalogue
- Discover new public wallpapers from the dedicated GitHub catalogue, without a browser update or importing a pack.
- Small static covers are fetched on catalogue refresh; verify and cache a video only when the user chooses it.
- Owner publishing remains separate from browser releases. Private pack imports are still supported.
