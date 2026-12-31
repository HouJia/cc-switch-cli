"""Exercise the actual release planning step with a local Git graph and fake gh."""
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile
import textwrap
import unittest


WORKFLOW = (Path(__file__).resolve().parents[1] / ".github/workflows/fork-sync.yml").read_text()
PLAN = textwrap.dedent(WORKFLOW.split("      - id: plan\n")[1].split("        run: |\n", 1)[1].split("\n  build:", 1)[0])


class ForkSync(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = dict(os.environ, HOME=tmp.name, GIT_CONFIG_NOSYSTEM="1",
                        PATH=tmp.name + os.pathsep + os.environ["PATH"])
        self.git("init", "-q", "-b", "personal")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.base = self.commit("README.md", "base")
        gh = self.root / "gh"
        gh.write_text('#!/bin/sh\nset -eu\ntest "$3" = "jace-$(git rev-parse HEAD)"\n'
                      'test "$FAKE_RELEASE" = complete || exit 1\necho false\n')
        gh.chmod(0o700)

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, env=self.env, text=True).strip()

    def commit(self, name, content):
        (self.root / name).write_text(content + "\n")
        self.git("add", name)
        self.git("commit", "-qm", content)
        return self.git("rev-parse", "HEAD")

    def plan(self, upstream, expected, release="complete"):
        output = self.root / "outputs"
        result = subprocess.run(["bash", "-c", PLAN], cwd=self.root, text=True, capture_output=True,
                                env=dict(self.env, UPSTREAM=upstream, GITHUB_OUTPUT=str(output),
                                         FAKE_RELEASE=release))
        if expected is None:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("CONFLICT", result.stdout)
            self.assertNotIn("needed=", output.read_text())
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(output.read_text().splitlines(),
                             ["base=" + self.git("rev-parse", "HEAD"), "needed=" + expected])

    def test_release_platforms(self):
        linux = {"linux-x64", "linux-x64-musl", "linux-arm64", "linux-arm64-musl"}
        self.assertEqual(set(re.findall(r"- platform: (\S+)", WORKFLOW)), linux)
        self.assertNotRegex(WORKFLOW, r"(?i)windows|darwin-x64|install\.ps1|macos-\d+-intel")
        files = {"cc-switch-cli-" + name + ".tar.gz" for name in linux | {"darwin-arm64"}}
        files.update({"cc-switch-darwin-arm64", "release-manifest.json", "install.sh"})
        published = WORKFLOW.split("assets=(", 1)[1].split(")", 1)[0].split()
        self.assertCountEqual(published, files)
        required = json.loads(PLAN.split("contains(", 1)[1].split(")", 1)[0])
        self.assertCountEqual(required, files | {"checksums.txt"})

    def test_installer_selects_only_published_archives(self):
        script = (Path(__file__).resolve().parents[1] / "install.sh").read_text()
        detect = script.split('main "$@"')[0] + """
uname() { if [[ "$1" == -s ]]; then echo "$OS_NAME"; else echo "$CPU"; fi; }
detect_asset
echo "$ASSET_NAME"
"""
        for system, cpu, libc, platform in [
            ("Darwin", "arm64", "auto", "darwin-arm64"),
            ("Linux", "x86_64", "auto", "linux-x64-musl"),
            ("Linux", "x86_64", "glibc", "linux-x64"),
            ("Linux", "aarch64", "auto", "linux-arm64-musl"),
            ("Linux", "aarch64", "glibc", "linux-arm64"),
            ("Darwin", "x86_64", "auto", None),
            ("Windows_NT", "x86_64", "auto", None),
        ]:
            with self.subTest(system=system, cpu=cpu, libc=libc):
                env = dict(self.env, OS_NAME=system, CPU=cpu, CC_SWITCH_LINUX_LIBC=libc,
                           CC_SWITCH_VERSION="latest")
                r = subprocess.run(["bash", "-c", detect], env=env, cwd=self.root,
                                   text=True, capture_output=True)
                if platform:
                    self.assertEqual(r.returncode, 0, r.stderr)
                    self.assertEqual(r.stdout.splitlines()[-1], f"cc-switch-cli-{platform}.tar.gz")
                else:
                    self.assertNotEqual(r.returncode, 0)
                    self.assertIn("Apple Silicon", r.stderr)

    def test_existing_release_skips_mac(self):
        self.assertIn("  build:\n    needs: mirror\n    if: needs.mirror.outputs.needed == 'true'", WORKFLOW)
        self.plan(self.base, "false")

    def test_missing_release(self):
        self.plan(self.base, "true", "missing")

    def test_new_upstream(self):
        self.git("switch", "-qc", "upstream")
        upstream = self.commit("README.md", "upstream")
        self.git("switch", "-q", "personal")
        self.commit("other", "change")
        self.plan(upstream, "true")

    def test_conflict_stops_before_mac(self):
        self.git("switch", "-qc", "upstream")
        upstream = self.commit("README.md", "upstream")
        self.git("switch", "-q", "personal")
        self.commit("README.md", "personal")
        self.plan(upstream, None)


if __name__ == "__main__":
    unittest.main()
