# NAS deployment

Receipt Master now deploys one backend API image. Shared Basalt inference runs independently on desk; see [configuration and migration](shared_inference.md).

The existing NAS service is `receipts` in `/data/docker/2_home_service.yaml`, with `/data/docker/data/receipts:/data`. Preserve this mount, existing account/database/photo data, JWT signing secret, and `prompt.toml`. APKs and update files remain in the API image.

Set `BASE_URL` in Compose and recreate the container. At startup, the API validates this path and writes it to `[general].base_url` in the existing `/data/config.toml` if missing or different. Omitting the variable preserves the saved value. Set it to `/` or an empty string to return to the root. Invalid paths abort startup without modifying the file. The separate `[inference].base_url` remains unchanged. Forward the complete path to the backend without stripping the prefix. Keep `download_network` and the existing `PUID`/`PGID` from `lsio.env`.

Use the following settings on `receipts`.

```yaml
environment:
  BASE_URL: "/receipts"
labels:
  - caddy.0.domain=app.zhuoyin.info
  - caddy.0.paths=receipts:8000
```

The Android default and the Web entry point are both `https://app.zhuoyin.info/receipts/`. Install the first path-aware Android build from GitHub. Browsers need to sign in again after the domain change.

Before deploying a tested image, replace `[ocr]` in the mounted `config.toml` with the complete `[inference]` template. Set `base_url` to the reachable desk address including `/v1`, the shared service API key, and its model ID. Keep the file private (0600). Remove `BACKEND_OCR_URL` and `BACKEND_OCR_API_KEY` from deployment environment settings; inference credentials come only from TOML. Do not reuse the retired OCR service key.

Shared model loading, unloading and GPU allocation belong to `local_llm`. The NAS configuration uses `http://192.168.1.20:8080/v1` and model `qwen3.8-flash-next-nvfp4`. The inference timeout is 1800 seconds. The [validation results](unified_backend_validation.md) record the initial migration.

A push to `main` runs the Android release workflow. It builds the signed APKs once, embeds them with the Web client in the API image, and runs the HTTP smoke tests, OSV and Trivy before publishing the dated tag and `latest` to GHCR. Set the repository variable `RECEIPT_BACKEND_ENDPOINT` to the phone-accessible HTTPS origin.

Use `image: ghcr.io/yzard/receipt-master-backend-api:latest` with `pull_policy: always`. The NAS needs read access to the package. After the workflow succeeds, preserve the old image, pull the new one and compare its digest and revision with the workflow before restarting only this service.

```sh
cd /data/docker
docker compose -f 2_home_service.yaml pull receipts
docker image inspect ghcr.io/yzard/receipt-master-backend-api:latest --format '{{.RepoDigests}} {{index .Config.Labels "org.opencontainers.image.revision"}}'
docker compose -f 2_home_service.yaml up -d --no-deps --pull never receipts
```

Check the running image ID, `https://app.zhuoyin.info/receipts/health` and the APK checksum against the GitHub release.
