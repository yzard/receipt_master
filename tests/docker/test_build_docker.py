"""Exercise build/publish ordering and failures without accessing any registry."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path


class BuildDockerTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.log = self.root / 'commands.jsonl'
        self.bin = self.root / 'bin'
        self.bin.mkdir()
        shutil.copyfile(Path(__file__).parents[2] / 'build_docker.sh', self.root / 'build_docker.sh')
        (self.root / 'docker').mkdir()
        shutil.copyfile(
            Path(__file__).parents[2] / 'docker/build_lifecycle.sh', self.root / 'docker/build_lifecycle.sh'
        )
        shutil.copyfile(Path(__file__).parents[2] / 'docker/scan_release.sh', self.root / 'docker/scan_release.sh')
        stub = '#!' + shutil.which('python3') + '''
import json, os, sys
from pathlib import Path
name = Path(sys.argv[0]).name
args = sys.argv[1:]
with open(os.environ['BUILD_TEST_LOG'], 'a') as log:
    log.write(json.dumps([name, *args]) + '\\n')
commands = [json.loads(line) for line in Path(os.environ['BUILD_TEST_LOG']).read_text().splitlines()]
failure = os.environ.get('BUILD_TEST_FAILURE', '')
if (failure == 'android' and name == 'build_android.sh'
    or failure == 'checks' and name == 'docker' and '--target' in args and 'checks' in args
    or failure == 'api_build' and name == 'docker' and '--load' in args and any(a.startswith('receipt-master-backend-api:') for a in args)
    or failure == 'smoke' and name == 'fake-python' and args[0].endswith('http_smoke.py')
    or failure == 'dependencies' and name == 'docker' and '--all-vulns' in args
    or failure == 'image_scan' and name == 'docker' and 'vuln,secret' in args
    or failure == 'push' and name == 'docker' and args[:2] == ['image', 'push']
    or failure == 'cleanup' and name == 'docker' and args[:2] == ['buildx', 'rm']
    or failure == 'latest_push' and name == 'docker' and args[:2] == ['image', 'push'] and args[-1].endswith(':latest')):
    sys.exit(37)
if name == 'docker' and args[:2] == ['image', 'inspect']:
    print('sha256:' + ('a' if args[-1].startswith('receipt-master-backend-api:') else 'b') * 64)
elif name == 'docker' and args[:1] == ['compose']:
    print('{}')
elif name == 'docker' and args[:1] == ['run'] and '-i' in args:
    sys.stdin.read()
elif name == 'fake-python' and args[0].endswith('build_state.py') and args[1] == 'probe' and os.environ['BUILD_TEST_REUSE'] == '1':
    print('sha256:' + 'c' * 64)
elif name == 'date':
    # A second clock read crosses midnight, exposing inconsistent image dates.
    print('20260929' if sum(c[0] == 'date' for c in commands) == 1 else '20260930')
'''
        for name in ['docker', 'fake-python', 'date']:
            script = self.bin / name
            script.write_text(stub)
            script.chmod(0o755)
        # Use the real interpreter for stubs; intercept only the pipeline's Python calls.
        python = self.bin / 'python3'
        python.write_text('#!/bin/sh\nexec "' + str(self.bin / 'fake-python') + '" "$@"\n')
        python.chmod(0o755)
        for name in ['build_web.sh', 'build_android.sh']:
            script = self.root / name
            script.write_text(stub)
            script.chmod(0o755)

    def run_build(self, *args, failure='', reuse=False):
        env = dict(os.environ, PATH=str(self.bin) + os.pathsep + os.environ['PATH'])
        for name in ['RECEIPT_BUILD_WORK', 'RECEIPT_BUILD_BUILDER']:
            env.pop(name, None)
        env.update(
            BUILD_TEST_LOG=str(self.log),
            BUILD_TEST_FAILURE=failure,
            BUILD_TEST_REUSE=str(int(reuse)),
            RECEIPT_BACKEND_ENDPOINT='https://receipts.example.test/',
        )
        result = subprocess.run(
            ['bash', str(self.root / 'build_docker.sh'), *args], env=env, cwd=self.root, capture_output=True, text=True
        )
        commands = [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []
        return result, commands

    def test_github_image_identifies_the_source_revision(self):
        with patch.dict(os.environ, GITHUB_SHA='a' * 40, GITHUB_REPOSITORY='owner/receipt_master'):
            result, commands = self.run_build('--publish', 'github', '--username', 'owner')
        self.assertEqual(result.returncode, 0, result.stderr)
        build = next(c for c in commands if '--load' in c)
        self.assertIn('org.opencontainers.image.revision=' + 'a' * 40, build)
        self.assertIn('org.opencontainers.image.source=https://github.com/owner/receipt_master', build)

    def test_local_build_tests_image_without_publishing(self):
        result, commands = self.run_build()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(any(c[0] == 'build_android.sh' for c in commands))
        smoke = next(c for c in commands if c[0] == 'fake-python' and c[1].endswith('http_smoke.py'))
        self.assertEqual(smoke[smoke.index('--image') + 1], 'sha256:' + 'a' * 64)
        self.assertFalse(any(c[:3] == ['docker', 'image', 'push'] for c in commands))
        builds = [c for c in commands if c[:3] == ['docker', 'buildx', 'build'] and '--load' in c]
        self.assertEqual(
            [c[c.index('--tag') + 1] for c in builds],
            ['receipt-master-backend-api:20260929'],
        )
        aliases = [c for c in commands if c[:3] == ['docker', 'image', 'tag']]
        self.assertEqual(
            [c[-2:] for c in aliases],
            [
                ['sha256:' + 'a' * 64, 'receipt-master-backend-api:latest'],
            ],
        )
        self.assertTrue(all(commands.index(c) > commands.index(smoke) for c in aliases))
        self.assertEqual([c for c in commands if c[0] == 'date'], [['date', '+%Y%m%d']])

    def test_each_registry_pushes_the_scanned_image_after_smoke(self):
        for registry, host in [('dockerhub', 'docker.io'), ('github', 'ghcr.io')]:
            with self.subTest(registry=registry):
                self.log.unlink(missing_ok=True)
                result, commands = self.run_build('--publish', registry, '--username', 'Example-User')
                self.assertEqual(result.returncode, 0, result.stderr)
                expected = [
                    f'{host}/example-user/receipt-master-backend-{c}:{tag}'
                    for tag in ['20260929', 'latest']
                    for c in ['api']
                ]
                pushes = [c for c in commands if c[:3] == ['docker', 'image', 'push']]
                self.assertEqual([c[-1] for c in pushes], expected)
                tags = [c for c in commands if c[:3] == ['docker', 'image', 'tag'] and c[-1].startswith(host + '/')]
                self.assertEqual(
                    [c[-2:] for c in tags],
                    [
                        ['sha256:' + ('b' if c == 'ocr' else 'a') * 64, ref]
                        for c, ref in zip(['api', 'api'], expected)
                    ],
                )
                smoke_index = next(
                    i for i, c in enumerate(commands) if c[0] == 'fake-python' and c[1].endswith('http_smoke.py')
                )
                dependencies = next(c for c in commands if '--all-vulns' in c)
                self.assertIn('/inputs/Cargo.lock', dependencies)
                archive = next(c for c in commands if c[:3] == ['docker', 'image', 'save'])
                self.assertEqual(archive[3:], ['sha256:' + 'a' * 64])
                scan = next(c for c in commands if 'vuln,secret' in c)
                self.assertEqual(scan[scan.index('--exit-code') + 1], '1')
                self.assertLess(smoke_index, commands.index(dependencies))
                self.assertLess(commands.index(dependencies), commands.index(archive))
                self.assertLess(commands.index(archive), commands.index(scan))
                self.assertTrue(all(commands.index(c) > commands.index(scan) for c in pushes + tags))
                self.assertFalse(any(c[:2] == ['docker', 'login'] for c in commands))
                self.assertEqual(sum(c[0] == 'date' for c in commands), 1)

    def test_ci_can_scan_without_publishing(self):
        result, commands = self.run_build('--security-scan')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(any('--all-vulns' in c for c in commands))
        self.assertTrue(any('vuln,secret' in c for c in commands))
        self.assertFalse(any(c[:3] == ['docker', 'image', 'push'] for c in commands))

    def test_reused_image_is_scanned_again_before_publishing(self):
        result, commands = self.run_build('--publish', 'dockerhub', '--username', 'tester', reuse=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(any(c[:3] == ['docker', 'buildx', 'build'] for c in commands))
        archive = next(c for c in commands if c[:3] == ['docker', 'image', 'save'])
        self.assertEqual(archive[3:], ['sha256:' + 'c' * 64])
        scan = next(c for c in commands if 'vuln,secret' in c)
        push = next(c for c in commands if c[:3] == ['docker', 'image', 'push'])
        self.assertLess(commands.index(scan), commands.index(push))

    def test_invalid_options_fail_before_any_work(self):
        for args in [
            ['--publish'],
            ['--publish', 'github'],
            ['--publish', 'unknown', '--username', 'tester'],
            ['--username', 'tester'],
            ['--tag', 'v1'],
            ['--publish', 'github', '--username', 'a/b'],
            ['--publish', 'github', '--username', 'tester', '--tag', '-bad'],
            ['--publish', 'github', '--username', 'tester', '--tag', 'x' * 129],
            ['--publish', 'github', '--username', 'tester', '--tag', 'v1;bad'],
            ['--publish', 'github', '--username', 'tester', '--username', 'another'],
            ['--push'],
        ]:
            with self.subTest(args=args):
                result, commands = self.run_build(*args)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertEqual(commands, [])

    def test_failed_build_checks_never_publish(self):
        for failure in ['checks', 'android', 'api_build', 'smoke', 'dependencies', 'image_scan']:
            with self.subTest(failure=failure):
                self.log.unlink(missing_ok=True)
                result, commands = self.run_build('--publish', 'github', '--username', 'tester', failure=failure)
                self.assertEqual(result.returncode, 1 if failure == 'image_scan' else 37, result.stderr)
                self.assertFalse(
                    any(c[:3] in [['docker', 'image', 'push'], ['docker', 'image', 'tag']] for c in commands)
                )

    def test_push_error_is_reported_and_stops_further_pushes(self):
        result, commands = self.run_build('--publish', 'dockerhub', '--username', 'tester', failure='push')
        self.assertEqual(result.returncode, 37, result.stderr)
        self.assertEqual(len([c for c in commands if c[:3] == ['docker', 'image', 'push']]), 1)
        self.assertNotIn('Published the backend API image', result.stdout)

    def test_latest_push_failure_does_not_claim_complete_publication(self):
        result, commands = self.run_build('--publish', 'github', '--username', 'tester', failure='latest_push')
        self.assertEqual(result.returncode, 37, result.stderr)
        pushes = [c[-1] for c in commands if c[:3] == ['docker', 'image', 'push']]
        self.assertEqual(
            pushes,
            [
                'ghcr.io/tester/receipt-master-backend-api:20260929',
                'ghcr.io/tester/receipt-master-backend-api:latest',
            ],
        )
        self.assertNotIn('Published the backend API image', result.stdout)

    def test_cleanup_is_scoped_to_the_invocation_builder(self):
        result, commands = self.run_build()
        self.assertEqual(result.returncode, 0, result.stderr)
        created = next(c for c in commands if c[:3] == ['docker', 'buildx', 'create'])
        builder = created[created.index('--name') + 1]
        builds = [c for c in commands if c[:3] == ['docker', 'buildx', 'build']]
        self.assertTrue(all(c[c.index('--builder') + 1] == builder for c in builds))
        self.assertEqual(commands[-2][:3], ['docker', 'buildx', 'rm'])
        self.assertEqual(commands[-2][-1], builder)
        self.assertTrue(any(a.endswith('build_cleanup.py') for a in commands[-1]))
        self.assertFalse(any('prune' in c for c in commands))
        result, _ = self.run_build(failure='cleanup')
        self.assertEqual(result.returncode, 37)
        self.assertIn('diagnostics retained', result.stderr)

    def test_help_performs_no_build(self):
        result, commands = self.run_build('--help')
        self.assertEqual(result.returncode, 0)
        self.assertIn('--publish dockerhub|github', result.stdout)
        self.assertEqual(commands, [])


if __name__ == '__main__':
    unittest.main()
