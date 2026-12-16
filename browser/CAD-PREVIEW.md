# Velocity CAD preview

This draft is for Windows 10 and 11 x64. Keep the test executable in its own folder. The build uses the separate %LOCALAPPDATA%\VelocityCADPreview profile, skips first-run setup and disables browser updates and default-browser registration. The first launch opens a local sample part.

## Try the editor

1. Open Velocity CAD from the cube in the sidebar, the main menu or `velocity://cad`.
2. Drag to orbit, Shift-drag to pan and scroll to zoom. Select a feature on the left to change its dimensions. Click the eye to suppress it.
3. Choose New, then Replace. Draw a rectangle on the grid, enter the height in millimetres and click Extrude. Choose Cut and draw a circle over the part. Check the depth and confirm Cut.
4. Save an editable .vcad project, open it again, and export a binary STL in millimetres. One working project autosaves locally. Save a file before switching projects or removing the preview profile.
5. Choose Open Onshape. A normal website tab opens the Onshape documents page or focuses an existing tab at that origin. Sign in there if needed. The editor does not upload, sync or convert local projects to Onshape. Use the CAD tab to return to your sketch.

## Preview scope

One part studio with up to 32 ordered features, XY profiles and Z extrusions. Curves are tessellated. Inspect exported meshes before using them. Features touching only along an edge or at a point can yield a non-manifold part. There is no sketch constraint solver, assembly workbench, STEP support or account sync.

Run `node tests/cad.test.cjs` from the browser folder. The main shell embeds the local modules with its existing content security policy. No website receives privileged browser commands. Windows smoke tests should cover save/open, reloading the draft, native window resizing, switching website tabs, WebGL in Onshape and the normal browser running alongside the preview.

Keep this PR in draft. The preview flag, profile handling and versioning require review before any release.
