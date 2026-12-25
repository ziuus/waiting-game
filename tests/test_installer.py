"""Hermetic installer tests. All process/desktop/build operations are stubbed."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

INSTALLER = Path(__file__).resolve().parents[1] / "install.sh"


class InstallerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="waiting-game-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.home = self.root / "home"
        self.checkout = self.root / "checkout with spaces"
        self.other = self.root / "unrelated"
        self.stubs = self.root / "stubs"
        self.stage = self.root / "stage"
        for path in (self.home, self.checkout, self.other, self.stubs, self.stage):
            path.mkdir()
        self.installer = self.checkout / "install.sh"
        shutil.copyfile(INSTALLER, self.installer)
        self.installer.chmod(0o755)
        self.artifact = self.checkout / "src-tauri/target/release/waiting-game"
        self.artifact.parent.mkdir(parents=True)
        self.artifact.write_text("#!/bin/sh\nexit 0\n")
        self.artifact.chmod(0o755)
        self.icon = self.checkout / "src-tauri/icons/icon.png"
        self.icon.parent.mkdir(parents=True)
        self.icon.write_bytes(b"fixture icon")
        (self.checkout / "waiting-game.conf").write_text("$waitingBin = __BIN_PATH__\n")
        self.log = self.root / "commands.log"

        for name in ("pkill", "killall", "hyprctl", "sleep", "nohup"):
            self.stub(name, 'printf "%s\\n" "${0##*/}" >> "$TEST_LOG"\nexit 0\n')
        # A synthetic running state means no native app is launched.
        self.stub("pgrep", 'printf "%s\\n" "${0##*/}" >> "$TEST_LOG"\nexit 0\n')
        self.stub(
            "pnpm",
            'printf "build:%s\\n" "$PWD" >> "$TEST_LOG"\n'
            '[ "$PWD" = "$EXPECTED_CHECKOUT" ] || exit 89\n'
            '[ "$BUILD_MODE" = success ] || exit 88\n',
        )
        self.stub(
            "cmp",
            '[ "$STAGE_MODE" = success ] || exit 1\n'
            'exec /usr/bin/cmp "$@"\n',
        )
        self.env = {
            "HOME": str(self.home),
            "PATH": f"{self.stubs}:/usr/bin:/bin",
            "TMPDIR": str(self.stage),
            "TEST_LOG": str(self.log),
            "EXPECTED_CHECKOUT": str(self.checkout),
            "BUILD_MODE": "success",
            "STAGE_MODE": "success",
        }

    def stub(self, name, body):
        path = self.stubs / name
        path.write_text("#!/bin/bash\n" + body)
        path.chmod(0o755)

    def existing_install(self):
        binary = self.home / ".local/bin/waiting-game-bin"
        binary.parent.mkdir(parents=True)
        binary.write_bytes(b"existing installed binary")
        config = self.home / ".config/hypr"
        config.mkdir(parents=True)
        (config / "waiting-game.conf").write_text("# user-edited module\n")
        (config / "hyprland.conf").write_text(
            "# keep unrelated waiting-game.conf comment\n"
            "source = ~/.config/hypr/waiting-game.conf\n"
            "monitor=fixture\n"
        )
        return binary, config

    def snapshot(self):
        return {
            str(path.relative_to(self.home)): (
                path.read_bytes() if path.is_file() else None,
                path.stat().st_mode,
            )
            for path in self.home.rglob("*")
        }

    def run_install(self, *, cwd=None):
        return subprocess.run(
            [str(self.installer), "--yes"],
            cwd=cwd or self.checkout,
            env=self.env,
            capture_output=True,
            text=True,
            timeout=10,
        )

    def assert_no_mutation(self, before, result):
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Installation Complete", result.stdout)
        self.assertEqual(self.snapshot(), before)
        self.assertNotIn("pkill", self.log.read_text())
        self.assertNotIn("killall", self.log.read_text())
        self.assertNotIn("nohup", self.log.read_text())
        self.assertEqual(list(self.stage.iterdir()), [])

    def test_failed_build_never_installs_stale_artifact(self):
        self.existing_install()
        before = self.snapshot()
        self.env["BUILD_MODE"] = "failure"
        self.assert_no_mutation(before, self.run_install())

    def test_missing_artifact_does_not_touch_existing_install(self):
        self.existing_install()
        self.artifact.unlink()
        before = self.snapshot()
        self.assert_no_mutation(before, self.run_install())

    def test_nonexecutable_artifact_does_not_touch_existing_install(self):
        self.existing_install()
        self.artifact.chmod(0o644)
        before = self.snapshot()
        self.assert_no_mutation(before, self.run_install())

    def test_missing_icon_does_not_touch_existing_install(self):
        self.existing_install()
        self.icon.unlink()
        before = self.snapshot()
        self.assert_no_mutation(before, self.run_install())

    def test_staging_failure_does_not_touch_existing_install(self):
        self.existing_install()
        before = self.snapshot()
        self.env["STAGE_MODE"] = "failure"
        self.assert_no_mutation(before, self.run_install())

    def test_install_from_unrelated_directory_preserves_custom_config(self):
        binary, cfg = self.existing_install()
        user_config = (cfg / "hyprland.conf").read_bytes()
        module = (cfg / "waiting-game.conf").read_bytes()
        result = self.run_install(cwd=self.other)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"build:{self.checkout}", self.log.read_text())
        self.assertEqual(binary.read_bytes(), self.artifact.read_bytes())
        self.assertEqual((cfg / "hyprland.conf").read_bytes(), user_config)
        self.assertEqual((cfg / "waiting-game.conf").read_bytes(), module)
        # The installed wrapper still resolves the exact checkout when invoked
        # from a different cwd (including a checkout path with spaces).
        wrapper = self.home / ".local/bin/waiting-game"
        status = subprocess.run(
            [str(wrapper), "status"], cwd=self.other, env=self.env,
            capture_output=True, text=True, timeout=10,
        )
        self.assertEqual(status.returncode, 0, status.stderr)
        self.assertIn("Waiting Game is running", status.stdout)
        self.assertEqual(list(self.stage.iterdir()), [])

    def test_clean_install_adds_one_source_line_and_preserves_reinstall(self):
        first = self.run_install(cwd=self.other)
        self.assertEqual(first.returncode, 0, first.stderr)
        cfg = self.home / ".config/hypr"
        line = f"source = {cfg / 'waiting-game.conf'}"
        self.assertEqual((cfg / "hyprland.conf").read_text().count(line), 1)
        (cfg / "waiting-game.conf").write_text("# customized after first install\n")
        second = self.run_install(cwd=self.other)
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertEqual((cfg / "hyprland.conf").read_text().count(line), 1)
        self.assertEqual(
            (cfg / "waiting-game.conf").read_text(), "# customized after first install\n"
        )


if __name__ == "__main__":
    unittest.main()
