#!/usr/bin/env bash
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
if (( $# > 1 )) || [[ ${1:-} != "" && ${1:-} != --prepare-only ]]; then
  echo 'Usage: ./build_android.sh [--prepare-only]' >&2
  exit 2
fi
source "$project_dir/docker/build_lifecycle.sh"
if [[ ${1:-} == --prepare-only ]]; then
  receipt_build_start prepare
else
  receipt_build_start android
fi
prepare_command=(python3)
if [[ ${1:-} != --prepare-only ]]; then
  command -v docker >/dev/null || { echo 'Docker is required.' >&2; exit 1; }
  docker info >/dev/null
  docker buildx version >/dev/null
  prepare_command=(docker run --rm -i --user "$(id -u):$(id -g)" \
    --mount "type=bind,source=$project_dir,target=$project_dir" \
    --entrypoint python3 python:3.12-slim)
fi
"${prepare_command[@]}" - "$project_dir" <<'PY'
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1])
workspace = root / 'build/flutter'
workspace.mkdir(parents=True, exist_ok=True)
shared = root / 'src/shared'
for name in ['pubspec.yaml', 'pubspec.lock', 'analysis_options.yaml', '.metadata']:
    shutil.copy2(shared / name, workspace / name)
# Direct links keep Dart edits and hot reload connected to canonical source files.
for name in ['lib']:
    target = workspace / name
    if target.is_symlink():
        target.unlink()
    elif target.exists():
        raise RuntimeError(f'Refusing to replace unexpected directory: {target}')
    target.symlink_to(shared / name, target_is_directory=True)
# Bootstrap injection must never write through to the canonical resources.
target = workspace / 'resources'
if target.is_symlink():
    target.unlink()
elif target.exists():
    shutil.rmtree(target)
shutil.copytree(shared / 'resources', target)
for name in ['android', 'ios', 'linux']:
    target = workspace / name
    if target.is_symlink():
        target.unlink()
    elif target.exists():
        shutil.rmtree(target)
    shutil.copytree(root / 'src' / name, target, ignore=shutil.ignore_patterns(
        '.gradle', '.kotlin', '.cxx', 'build', 'local.properties', 'key.properties',
        '*.keystore', '*.jks', 'ephemeral', 'Generated.xcconfig',
        'flutter_export_environment.sh', 'GeneratedPluginRegistrant.*', 'Pods', '.symlinks'))
print(f'Flutter workspace: {workspace}')
PY

if [[ ${1:-} == --prepare-only ]]; then
  exit 0
fi
# The shared lifecycle serializes preparation, version allocation and publication.
signing_dir="$project_dir/build/android-signing"
mkdir -p "$signing_dir" "$project_dir/build/mobile"
chmod 700 "$signing_dir"
# GitHub releases use only the existing repository secret. Local keys cannot enter publication.
if [[ "${RECEIPT_OFFICIAL_RELEASE:-false}" == true ]]; then
  signing_file="${RUNNER_TEMP:?GitHub Actions required for publication}/receipt-release.keystore"
  if [[ ! -s "$signing_file" ]]; then
    echo 'Missing GitHub Actions Receipt Master signing identity' >&2
    exit 1
  fi
else
  signing_file="$signing_dir/debug.keystore"
  if [[ ! -f "$signing_dir/debug.keystore" && -f "$HOME/.android/debug.keystore" ]]; then
    cp "$HOME/.android/debug.keystore" "$signing_dir/debug.keystore"
  fi
  if [[ ! -f "$signing_dir/debug.keystore" ]]; then
    docker run --rm --platform linux/amd64 --user "$(id -u):$(id -g)" \
      --mount "type=bind,source=$signing_dir,target=/signing" \
      eclipse-temurin:21-jdk-jammy keytool -genkeypair \
      -keystore /signing/debug.keystore -storepass android -alias androiddebugkey \
      -keypass android -dname 'CN=Android Debug,O=Android,C=US' \
      -keyalg RSA -keysize 2048 -validity 10000
  fi
fi
chmod 600 "$signing_file"
# Include the signing identity in cache invalidation without exposing the key.
signing_hash="$(docker run --rm --platform linux/amd64 \
  --mount "type=bind,source=$signing_file,target=/signing/receipt.keystore,readonly" \
  eclipse-temurin:21-jdk-jammy sha256sum /signing/receipt.keystore)"
bootstrap_file="${RECEIPT_BOOTSTRAP_FILE:-$project_dir/build/mobile-config/backend_defaults.json}"
if [[ ! -f "$bootstrap_file" ]]; then
  echo 'Missing backend defaults. Run ./build_docker.sh first or set RECEIPT_BOOTSTRAP_FILE.' >&2
  exit 1
fi
bootstrap_file="$(realpath "$bootstrap_file")"
receipt_target_inputs android build_android.sh build_ios.sh build_docker.sh src/shared src/android tests/shared tests/docker docker/android.Dockerfile docker/android.Dockerfile.dockerignore docker/android_release.py docker/apply_mobile_defaults.py docker/prepare_ios_defaults.py docker/validate_mobile_defaults.py docker/service-entrypoint.sh docker/scan_release.sh src/backend_api/resources/localizations.json
docker run --rm --user "$(id -u):$(id -g)" \
  --mount "type=bind,source=$project_dir,target=/workspace,readonly" \
  --mount "type=bind,source=$bootstrap_file,target=/defaults.json,readonly" \
  python:3.12-slim python /workspace/docker/validate_mobile_defaults.py /defaults.json
bootstrap_hash="$(docker run --rm --mount "type=bind,source=$bootstrap_file,target=/defaults.json,readonly" \
  python:3.12-slim sha256sum /defaults.json)"
receipt_key="$("${receipt_state[@]}" fingerprint "${receipt_inputs[@]}" --value "${bootstrap_hash%% *}" --value "${signing_hash%% *}" --value "${RECEIPT_OFFICIAL_RELEASE:-false}")"
receipt_target_probe build/mobile/receipt_master.apk build/mobile/receipt-master-arm64.apk build/mobile/receipt-master-x86_64.apk build/mobile/android-update.json build/mobile/updates playground/android-release-state.json
if [[ "$receipt_reuse" == reusable ]]; then
  echo 'Android inputs and final outputs are unchanged; reusing the release APKs.'
  exit 0
fi
release_tool=(docker run --rm --user "$(id -u):$(id -g)" \
  --mount "type=bind,source=$project_dir,target=$project_dir" \
  --mount "type=bind,source=$signing_file,target=/signing/receipt.keystore,readonly" \
  --mount "type=bind,source=$bootstrap_file,target=/bootstrap.json,readonly" \
  python:3.12-slim python "$project_dir/docker/android_release.py")
build_number="$("${release_tool[@]}" choose --root "$project_dir" --bootstrap /bootstrap.json --signer /signing/receipt.keystore)"
for attempt in 1 2; do
  receipt_docker_build --platform linux/amd64 --target artifacts \
    --secret "id=android_release_key,src=$signing_file" \
    --secret "id=mobile_defaults,src=$bootstrap_file" \
    --build-arg "MOBILE_CONFIG_FINGERPRINT=${bootstrap_hash%% *}" \
    --build-arg "SIGNING_FINGERPRINT=${signing_hash%% *}" \
    --build-arg "OFFICIAL_RELEASE=${RECEIPT_OFFICIAL_RELEASE:-false}" \
    --build-arg "ANDROID_BUILD_NUMBER=$build_number" \
    --output "type=local,dest=$project_dir/build/android-staging" \
    --file "$project_dir/docker/android.Dockerfile" "$project_dir"
  result="$("${release_tool[@]}" publish --root "$project_dir")"
  if [[ "$result" == published ]]; then
    receipt_target_record
    echo "Android build $build_number published: $project_dir/build/mobile"
    exit 0
  fi
  build_number="$result"
done
echo 'APK changed unexpectedly during publication; no new release was published.' >&2
exit 1
