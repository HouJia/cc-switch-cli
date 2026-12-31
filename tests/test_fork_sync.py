"""Exercise the actual release planning step with a local Git graph and fake gh."""
import os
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
