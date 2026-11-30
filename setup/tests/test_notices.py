"""The notices check: THIRD-PARTY-NOTICES.txt must name exactly what ships, each with its licence text."""

import json
import os
import shutil
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import notices  # noqa: E402

MIT = "MIT License\n\nCopyright (c) Example Authors\n\nPermission is hereby granted...\n"
LOCK = """version = 4

[[package]]
name = "formtray"
version = "0.1.0"
dependencies = ["formtray-core", "tauri"]

[[package]]
name = "formtray-cli"
version = "0.1.0"
dependencies = ["formtray-core"]

[[package]]
name = "formtray-core"
version = "0.1.0"
dependencies = ["serde 1.0.0"]

[[package]]
name = "serde"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "serde"
version = "0.9.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "tauri"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"""


def scratch(case: unittest.TestCase) -> str:
    folder = tempfile.mkdtemp()
    case.addCleanup(shutil.rmtree, folder, True)
    return folder


def write(path: str, text: str) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


class NoticesCheck(unittest.TestCase):
    def setUp(self) -> None:
        self.repo = scratch(self)
        write(os.path.join(self.repo, "Cargo.lock"), LOCK)
        self.packages = {
            "": {"name": "frontend"},
            "node_modules/vite": {"version": "8.0.0", "dev": True, "license": "MIT"},
            "node_modules/typescript": {"version": "7.0.0", "dev": True},
        }
        self.save_lock()

    def save_lock(self) -> None:
        write(os.path.join(self.repo, "frontend", "package-lock.json"), json.dumps({"packages": self.packages}))

    def sections(self, crates=(("serde", "1.0.0"), ("tauri", "2.0.0")), vite="8.0.0", npm=()):
        made = [notices.Section("crate", n, v, "MIT", "https://example.org", [("LICENSE", MIT)]) for n, v in crates]
        made.append(notices.Section("build", "vite", vite, "MIT", "https://example.org", [("LICENSE.md", MIT)]))
        made += [notices.Section("npm", n, v, "MIT", "https://example.org", [("LICENSE", MIT)]) for n, v in npm]
        return made

    def save(self, sections) -> None:
        write(os.path.join(self.repo, notices.NOTICES_NAME), notices.render(sections))

    def test_a_file_naming_every_shipped_crate_and_the_build_tool_passes(self) -> None:
        self.save(self.sections())
        self.assertEqual(notices.check(self.repo), [])

    def test_a_missing_notices_file_fails(self) -> None:
        self.assertEqual(notices.check(self.repo), ["THIRD-PARTY-NOTICES.txt is missing"])

    def test_a_crate_that_ships_without_a_notice_fails(self) -> None:
        self.save(self.sections(crates=[("serde", "1.0.0")]))
        self.assertEqual(notices.check(self.repo), ["crate tauri 2.0.0 ships but has no notice"])

    def test_a_crate_version_that_no_longer_ships_fails(self) -> None:
        self.save(self.sections(crates=[("serde", "0.9.0"), ("tauri", "2.0.0")]))
        self.assertEqual(notices.check(self.repo), ["crate serde 1.0.0 ships but has no notice",
                                                    "crate serde 0.9.0 has a notice but no longer ships"])

    def test_a_new_production_npm_package_needs_a_notice_but_dev_packages_do_not(self) -> None:
        self.packages["node_modules/lit"] = {"version": "3.0.0", "license": "BSD-3-Clause"}
        self.save_lock()
        self.save(self.sections())
        self.assertEqual(notices.check(self.repo), ["npm lit 3.0.0 ships but has no notice"])
        self.save(self.sections(npm=[("lit", "3.0.0")]))
        self.assertEqual(notices.check(self.repo), [])

    def test_a_vite_upgrade_needs_the_notices_regenerated(self) -> None:
        self.save(self.sections(vite="7.0.0"))
        self.assertEqual(notices.check(self.repo), ["build vite 8.0.0 ships but has no notice",
                                                    "build vite 7.0.0 has a notice but no longer ships"])

    def test_a_section_with_no_licence_text_must_say_why(self) -> None:
        bare = [s if s.name != "tauri" else notices.Section("crate", "tauri", "2.0.0", "MIT", "x", []) for s in self.sections()]
        self.save(bare)
        self.assertEqual(notices.check(self.repo), ["crate tauri 2.0.0 has neither a licence text nor a note saying why"])

    def test_written_texts_read_back_unchanged_and_shared_texts_are_printed_once(self) -> None:
        sections = self.sections()
        text = notices.render(sections)
        self.assertEqual(text.count("Permission is hereby granted"), 1)
        back = {(s.kind, s.name, s.version): s.files for s in notices.parse(text)}
        self.assertEqual(back, {(s.kind, s.name, s.version): s.files for s in sections})


class ShippedCrates(unittest.TestCase):
    def test_both_programs_and_everything_they_reach_are_counted_once(self) -> None:
        repo = scratch(self)
        write(os.path.join(repo, "Cargo.lock"), LOCK)
        self.assertEqual(notices.notices_crates.locked_crates(repo), [("serde", "1.0.0"), ("tauri", "2.0.0")])

    def test_a_lock_file_without_the_shipped_programs_is_refused(self) -> None:
        repo = scratch(self)
        write(os.path.join(repo, "Cargo.lock"), LOCK.replace('name = "formtray-cli"', 'name = "other"'))
        with self.assertRaisesRegex(ValueError, "formtray-cli"):
            notices.notices_crates.locked_crates(repo)


UPSTREAM_SOURCE = """Upstream licence files for this package, fetched from its source repository.
Repository: https://github.com/example/serde
Ref: abc123
Files:
  LICENSE-MIT: https://github.com/example/serde/blob/abc123/LICENSE-MIT
"""
RECONSTRUCTED_SOURCE = """reconstructed from SPDX MPL-2.0, holders from authors in the crate's Cargo.toml

No licence file exists upstream for this package.
Standard text: spdx/license-list-data v3.29.0
  LICENSE: https://github.com/spdx/license-list-data/blob/v3.29.0/text/MPL-2.0.txt
"""


class VendoredTexts(unittest.TestCase):
    def setUp(self) -> None:
        self.repo = scratch(self)
        self.folder = os.path.join(self.repo, notices.notices_crates.VENDORED_DIR, "serde-1.0.0")

    def test_a_crate_without_a_vendored_folder_has_none(self) -> None:
        self.assertIsNone(notices.notices_crates.vendored_texts(self.repo, ("serde", "1.0.0")))

    def test_upstream_texts_come_back_without_the_source_file_and_name_their_url(self) -> None:
        write(os.path.join(self.folder, "LICENSE-MIT"), MIT)
        write(os.path.join(self.folder, "SOURCE.txt"), UPSTREAM_SOURCE)
        files, line = notices.notices_crates.vendored_texts(self.repo, ("serde", "1.0.0"))
        self.assertEqual(files, [("LICENSE-MIT", MIT)])
        self.assertIn("upstream files: LICENSE-MIT from https://github.com/example/serde/blob/abc123/LICENSE-MIT", line)

    def test_a_reconstructed_text_says_so(self) -> None:
        write(os.path.join(self.folder, "LICENSE"), MIT)
        write(os.path.join(self.folder, "SOURCE.txt"), RECONSTRUCTED_SOURCE)
        _files, line = notices.notices_crates.vendored_texts(self.repo, ("serde", "1.0.0"))
        self.assertIn("reconstructed from the SPDX standard text", line)
        self.assertIn("v3.29.0/text/MPL-2.0.txt", line)

    def test_a_source_file_without_a_text_is_refused(self) -> None:
        write(os.path.join(self.folder, "SOURCE.txt"), UPSTREAM_SOURCE)
        with self.assertRaisesRegex(ValueError, "no licence text"):
            notices.notices_crates.vendored_texts(self.repo, ("serde", "1.0.0"))

    def test_the_repo_keeps_a_text_for_every_crate_published_without_one(self) -> None:
        with open(os.path.join(notices.REPO, notices.NOTICES_NAME), encoding="utf-8") as handle:
            sections = notices.parse(handle.read())
        bare = [f"{s.name} {s.version}" for s in sections if s.kind == "crate" and not s.files]
        self.assertEqual(bare, [])


if __name__ == "__main__":
    unittest.main()
