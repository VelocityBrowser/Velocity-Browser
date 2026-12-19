# Velocity v0.1.32

- Improved tab hit areas with separate Windows resize and drag regions.
- VelMods supports a private local video wallpaper library with category filtering, search, previews and import of declarative .velmods packs. Removed all previous generated artwork and built-in theme packs.
- Applying a VelMod takes priority over a saved custom image or GIF without deleting it. Deactivating the mod restores the original personal wallpaper. Choosing a new personal wallpaper pauses only the mod wallpaper.
- Live wallpaper videos are muted, use one active player, pause when the app is inactive or on other pages, retain only the selected player for quick resumption and can be switched to a static cover. Store cards use static covers; previews play only on demand.
- Select any accent using the colour wheel, brightness slider or hex code. Saving a colour or clicking away no longer closes the expanded picker.

### Live shared VelMods catalogue
- Discover new public wallpapers from the dedicated GitHub catalogue, without a browser update or importing a pack.
- Small static covers are fetched on catalogue refresh; verify and cache a video only when the user chooses it.
- Owner publishing remains separate from browser releases. Private pack imports are still supported.

### Faster wallpaper playback
- Warm the selected verified video immediately when a mod is applied, retain it paused when leaving the start page, and resume it on return.
- Use bounded open-ended video ranges, readiness callbacks, muted autoplay and a retry control rather than a silent static fallback.
