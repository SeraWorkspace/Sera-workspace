import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BAR = "sp.bar('Sales', labels=['a', 'b'], values=[1, 2]).html"

BRAND = "sp.config(font='Georgia', gridlines=True, palette=[0x0B2A5B, 0xD9793A])"


class ConfigFileTest(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def home(self, name: str) -> Path:
        folder = self.root / name
        folder.mkdir(exist_ok=True)

        return folder

    def run_in(self, project: str, *lines: str, home: str = "home") -> tuple[str, str]:
        folder = str(self.home(home))
        done = subprocess.run(
            [sys.executable, "-c", "\n".join(("import seraplot as sp", *lines))],
            cwd=self.home(project),
            env={**os.environ, "HOME": folder, "USERPROFILE": folder, "PYTHONUTF8": "1"},
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        self.assertEqual(done.returncode, 0, done.stderr)

        return done.stdout.strip(), done.stderr

    def write_default(self, text: str) -> None:
        folder = self.home("home") / ".seraplot"
        folder.mkdir()
        (folder / "config.json").write_text(text, encoding="utf-8")

    def test_a_file_saved_in_one_project_draws_the_same_in_another(self) -> None:
        saved, _ = self.run_in("x", BRAND, "sp.save_config('brand.json')", f"print({BAR})")
        plain, _ = self.run_in("y", f"print({BAR})", home="other")
        loaded, notes = self.run_in(
            "y",
            "print(end='' if sp.load_config('../x/brand.json') else 'missing')",
            f"print({BAR})",
            home="other",
        )

        self.assertEqual(loaded, saved)
        self.assertNotEqual(loaded, plain)
        self.assertEqual(notes, "")

    def test_several_named_configs_live_side_by_side(self) -> None:
        self.run_in(
            "x",
            BRAND,
            "sp.save_config(name='brand')",
            "sp.reset_config()",
            "sp.config(font='Arial')",
            "sp.save_config(name='print')",
        )
        names, _ = self.run_in("y", "print(sp.list_configs())")
        state, _ = self.run_in("y", "sp.load_config(name='print')", "print(sp.config._state)")

        self.assertEqual(names, "['brand', 'print']")
        self.assertEqual(state, "{'font': 'Arial'}")

    def test_a_reset_empties_what_the_next_save_writes(self) -> None:
        state, _ = self.run_in(
            "x",
            BRAND,
            "sp.reset_config()",
            "import json",
            "print(json.load(open(sp.save_config('empty.json')))['visual'])",
        )

        self.assertEqual(state, "{}")

    def test_the_file_names_its_version_and_another_one_warns(self) -> None:
        version, _ = self.run_in("x", BRAND, "sp.save_config('b.json')", "print(sp.__version__)")
        file = self.root / "x" / "b.json"
        payload = json.loads(file.read_text(encoding="utf-8"))

        self.assertEqual(payload["seraplot"], version)

        payload["seraplot"] = "1.0.0"
        payload["visual"]["sparkle"] = True
        file.write_text(json.dumps(payload), encoding="utf-8")
        state, notes = self.run_in("x", "sp.load_config('b.json')", "print(sp.config._state)")

        self.assertIn("saved with SeraPlot 1.0.0", notes)
        self.assertIn("no setting named sparkle", notes)
        self.assertIn("Georgia", state)

    def test_a_missing_file_says_so(self) -> None:
        found, _ = self.run_in("x", "print(sp.load_config('none.json'))")

        self.assertEqual(found, "False")

    def test_a_name_cannot_leave_the_config_folder(self) -> None:
        for name in ("../brand", "a/b", "", ".hidden"):
            with self.subTest(name=name):
                refused, _ = self.run_in(
                    "x",
                    f"try: sp.save_config(name={name!r})",
                    "except ValueError: print('refused')",
                )
                self.assertEqual(refused, "refused")

    def test_the_default_file_loads_with_the_import(self) -> None:
        self.run_in("x", BRAND, "sp.config.add_alias('build_bar_chart', 'mybar')", "sp.save_config()")
        state, _ = self.run_in("y", "print(sp.config._state['font'], callable(sp.mybar))")

        self.assertEqual(state, "Georgia True")

    def test_a_damaged_default_file_never_stops_the_import(self) -> None:
        self.write_default("{ not json")
        state, notes = self.run_in("x", "print(sp.config._state)")

        self.assertEqual(state, "{}")
        self.assertIn("was not loaded", notes)


if __name__ == "__main__":
    unittest.main()
