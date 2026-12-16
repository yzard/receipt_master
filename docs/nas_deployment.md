# NAS deployment

Receipt Master now deploys one backend API image. Shared Basalt inference runs independently on desk; see [configuration and migration](shared_inference.md).

The existing NAS service is `receipts` in `/data/docker/2_home_service.yaml`, with `/data/docker/data/receipts:/data`. Preserve this mount, existing account/database/photo data, JWT signing secret, and `prompt.toml`. APKs and update files remain in the API image.

Keep the existing `download_network` and Caddy routing from `receipts.zhuoyin.info` to container port 8000, and the existing `PUID`/`PGID` from `lsio.env`. No new public inference port is needed on the NAS.

Before deploying a tested image, replace `[ocr]` in the mounted `config.toml` with the complete `[inference]` template. Set `base_url` to the reachable desk address including `/v1`, the shared service API key, and its model ID. Keep the file private (0600). Remove `BACKEND_OCR_URL` and `BACKEND_OCR_API_KEY` from deployment environment settings; configuration now comes only from TOML. Do not reuse the retired OCR service key.

Shared model loading, unloading and GPU allocation belong to `local_llm`. The NAS configuration uses `http://192.168.1.20:8080/v1` and model `qwen3.8-flash-next-nvfp4`. The inference timeout is 1800 seconds. The [validation results](unified_backend_validation.md) record the initial migration.

A push to `main` runs the Android release workflow. It builds the signed APKs once, embeds them with the Web client in the API image, and runs the HTTP smoke tests, OSV and Trivy before publishing the dated tag and `latest` to GHCR. Set the repository variable `RECEIPT_BACKEND_ENDPOINT` to the phone-accessible HTTPS origin.

Use `image: ghcr.io/yzard/receipt-master-backend-api:latest` with `pull_policy: always`. The NAS needs read access to the package. After the workflow succeeds, preserve the old image, pull the new one and compare its digest and revision with the workflow before restarting only this service.

```sh
cd /data/docker
docker compose -f 2_home_service.yaml pull receipts
docker image inspect ghcr.io/yzard/receipt-master-backend-api:latest --format '{{.RepoDigests}} {{index .Config.Labels "org.opencontainers.image.revision"}}'
docker compose -f 2_home_service.yaml up -d --no-deps --pull never receipts
```

Check the running image ID, `https://receipts.zhuoyin.info/health` and the APK checksum against the GitHub release.
