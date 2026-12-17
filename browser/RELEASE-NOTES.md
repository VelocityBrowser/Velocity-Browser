# Velocity v0.1.26

- Fixed CAD Save and Export STL buttons: they now use native Windows file dialogs instead of internal browser downloads.
- Save creates an editable .vcad project; Export STL writes the binary mesh in millimetres. Completion messages appear only after the file has been written.
- Open supports .vcad and .json projects through the native file picker. Save & replace keeps the draft intact if saving fails or is cancelled.
- Added CAD file round-trip, error, cancellation and STL byte-integrity regression tests.
