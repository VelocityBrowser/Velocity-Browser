"""Apply Velocity's native-shell changes to a pinned Servo checkout.

Upstream source remains under its original licenses. Do not copy production
profiles or enable privileged browser IPC in website content.
"""
import argparse
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent
LOCK = json.loads((ROOT / "servo.lock.json").read_text(encoding="utf-8"))
TITLE = "Velocity Engine (Experimental)"
PATCHES = {
    "ports/servoshell/desktop/headed_window.rs": [
        ('pub(crate) const INITIAL_WINDOW_TITLE: &str = "Servo";',
         'pub(crate) const INITIAL_WINDOW_TITLE: &str = "Velocity Engine (Experimental)";'),
        ('self.winit_window.set_title(&title);',
         'self.winit_window.set_title(&format!("{title} — Velocity Engine (Experimental)"));'),
    ],
    "ports/servoshell/desktop/gui.rs": [
        ('context.egui_ctx.set_fonts(font_definitions);',
         '''context.egui_ctx.set_fonts(font_definitions);
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = egui::Color32::from_rgb(18, 18, 23);
        visuals.panel_fill = egui::Color32::from_rgb(18, 18, 23);
        visuals.selection.bg_fill = egui::Color32::from_rgb(167, 23, 55);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(184, 25, 60);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(66, 29, 42);
        context.egui_ctx.set_visuals(visuals);'''),
        ('let back_button =\n                                ui.add_enabled',
         '''ui.label(egui::RichText::new("V").strong().color(egui::Color32::from_rgb(255, 56, 92)))
                                .on_hover_text("Velocity Engine — experimental, powered by Servo");
                            ui.add_space(4.0);
                            let back_button =
                                ui.add_enabled'''),
    ],
    "ports/servoshell/prefs.rs": [
        ('homepage: "https://servo.org".into(),',
         'homepage: "about:blank".into(),'),
        ('#[cfg(target_os = "windows")]\npub fn default_config_dir() -> Option<PathBuf> {\n    let mut config_dir = ::dirs::config_dir().unwrap();\n    config_dir.push("Servo");',
         '#[cfg(target_os = "windows")]\npub fn default_config_dir() -> Option<PathBuf> {\n    let mut config_dir = ::dirs::config_dir()?;\n    config_dir.push("VelocityEngineExperimental");'),
    ],
    "ports/servoshell/Cargo.toml": [
        ('FileDescription = "ServoShell"', 'FileDescription = "Velocity Engine (Experimental)"'),
        ('ProductName = "ServoShell"', 'ProductName = "Velocity Engine (Experimental)"'),
    ],
    "ports/servoshell/build.rs": [
        ('res.set_icon("../../resources/servo.ico");',
         'res.set_icon("../../resources/velocity-experimental.ico");'),
    ],
}

def git(source, *args):
    return subprocess.check_output(["git", "-C", str(source), *args])

def patched(path, original):
    text = original.decode("utf-8")
    for before, after in PATCHES[path]:
        if text.count(before) != 1:
            raise RuntimeError(f"Upstream anchor changed: {path}: {before[:80]}")
        text = text.replace(before, after, 1)
    return text.encode("utf-8")

def prepare(source, check=False):
    if git(source, "rev-parse", "HEAD").decode().strip() != LOCK["commit"]:
        raise RuntimeError("Checkout is not the pinned Servo revision.")
    changes = []
    for name in PATCHES:
        original = git(source, "show", f"HEAD:{name}")
        desired = patched(name, original)
        target = source / name
        current = target.read_bytes().replace(b"\r\n", b"\n")
        if current not in (original, desired):
            raise RuntimeError(f"Refusing to overwrite local edits: {target}")
        changes.append((target, desired))
    icon = (ROOT.parent / "browser" / "assets" / "velocity.ico").read_bytes()
    if not icon.startswith(b"\x00\x00\x01\x00"):
        raise RuntimeError("Missing or invalid Velocity ICO")
    target = source / "resources" / "velocity-experimental.ico"
    if target.exists() and target.read_bytes() != icon:
        raise RuntimeError(f"Refusing to overwrite {target}")
    changes.append((target, icon))
    if not check:
        for target, content in changes:
            target.write_bytes(content)
    print(f"Validated {len(changes)} files for Servo {LOCK['tag']} at {LOCK['commit']}.")
    if check:
        print("Check only — no files written.")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=pathlib.Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    prepare(args.source.resolve(), args.check)
