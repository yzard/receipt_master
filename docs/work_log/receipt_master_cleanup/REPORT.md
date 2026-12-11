# Receipt Master NAS cleanup

Completed 2026-12-03T03:47:02-05:00. The archive is `nas:/data/docker/backups/receipt_master`. It contains 31 verified OCR cases, 32 original receipt photos, and 13 historical comparison reports. OCR means optical character recognition.

The archive contains 83 files and 88,717,299 bytes. Cleanup removed a duplicate working tree and sent 19 obsolete files to the NAS user’s Trash. Fourteen evaluation directories remain for a retention decision.

## Desktop sessions and search

I searched the Arch home directory first. The desktop thread index at `~/.codex/state_5.sqlite` identified the conversation names and origins. I read it through an immutable, read-only connection. I read conversation files in place and decompressed archived files to a pipe.

The following paths are relative to `/home/zyin` on Arch. Dates use UTC. The local desktop index identifies these as Codex Desktop or Work Desktop sessions.

1. `$grill-me 我要建一个android和ios都有的app, 这个app的作用很明确, 我平时生活买grocer…` ran from October 2 through November 15, 2026. The stored title ends with an ellipsis. This is the primary receipt conversation.
   `~/.codex/sessions/2026/10/01/rollout-2026-10-01T23-37-04-01a0a58d-4983-7000-853a-28be0bb6d36e_01a0faaf-db65-7042-952e-847ab127de9f.jsonl`
2. `共享 Qwen3.8 27B Docker 层` ran from October 24 through October 26, 2026. It covers shared model packaging and supplies no receipt backup layout.
   `~/.codex/sessions/2026/10/24/rollout-2026-10-24T09-07-53-01a16e06-5f4e-77c2-ad0d-c1dea3278203.jsonl.zst`
3. `Webgui和Android客户端, 除了mapview的缩略图, 其他都应该用thumbnails, 而不是thum…` ran from September 8 through November 10, 2026. This Momento thread mentions receipt deployment filenames in its November 10 records. It provided no selection criteria for receipt photos.
   `~/.codex/sessions/2026/09/08/rollout-2026-09-08T13-46-58-01a08221-58af-74b1-8b15-e73b909032f0.jsonl.zst`

The October 25 messages name McDonald’s and Dunkin’ as test receipts. On November 10, the primary thread records removal of three deployment backups and retention of the OCR evaluation directory. Those three earlier removals are outside this cleanup.

On November 13, the user requested a Basalt comparison against the earlier IQ3_S results. Both runs used 30 confirmed receipts and 31 photos, including one two-page receipt. The November 13–14 messages identify the H Mart discount, weight, and product-mapping cases. The November 15 messages identify the restaurant classification and expanded-header tests.

I searched common ChatGPT and OpenAI profile names in `~/.config`, `~/.local/share`, and `~/.cache`. I also searched the Codex Electron profile, Chromium-family and Firefox storage, Flatpak profiles, and AppImage locations. The Snap home directory was absent.

Searches covered IndexedDB, LevelDB, local and session storage, SQLite history files, and browser caches. Receipt terms occurred in browser storage and caches. The readable project conversation supplied the selection evidence.

I searched the home filesystem for export names and searched Markdown in Downloads, Documents, exports, and dev for relevant terms. I inspected seven ZIP file listings in user export locations. I also searched raw and compressed Codex session records. Search terms included `receipt_master`, `receipt`, `ocr`, `/data/docker`, and `backups/receipt_master`. No standalone ChatGPT conversation export or earlier explicit receipt backup layout surfaced.

I did not search the MacBook. Arch supplied the original desktop conversation, and the SSH configuration did not identify a Mac host. A read-only Mac conversation export or an existing SSH alias identified as the Mac would support a separate search.

## Archive contents and verification

The primary session places the evaluation under `/data/docker` and refers to the shared `/data/docker/backups` parent. The NAS has project backup directories there. The requested `receipt_master` child did not exist. I created it with owner-only access and chose the internal layout below. All copies used exclusive file creation.

| Location | Files | Contents |
|---|---:|---|
| `samples/` | 32 | 31 photos from the baseline and the separate expanded-header photo. |
| `cases/` | 13 | Case snapshots with confirmed values, the focused test input, OCR prompts, and inference settings. |
| `expected/` | 2 | Historical confirmed receipts for the two H Mart comparisons. |
| `results/` | 21 | 13 run reports and eight H Mart comparison or diagnostic records. |
| `scripts/` | 13 | Original evaluation scripts, the HTTP test helper, and the restaurant audit preparation script. |
| `index.json` | 1 | Maps each run to its case file, sample root, report, and available settings. |
| `SHA256SUMS` | 1 | SHA-256 checksums for the 81 copied files and index.json. |


The 81 source files total 88,702,886 bytes. I matched each source and destination by file size and SHA-256, a digest of the file contents. I also resolved every report’s receipt IDs against its case snapshot and matched every referenced photo to the hash recorded in the snapshot.

For each case photo, join the sample root in `index.json` to the image path in the snapshot. The snapshot’s `expected` field contains the confirmed values. Reports contain the observed values. Byte-identical snapshots and settings share an archive path.

The archived scripts preserve their historical absolute paths and runtime dependencies. Some read the old evaluation database or prompt paths. The copy checks did not execute the scripts, start containers, or rerun OCR.

The NAS passed `sha256sum --check --status SHA256SUMS` after cleanup. The SHA-256 of `SHA256SUMS` was `0766d9181c07fa8ba584f9698ae4b01d1846718d8d63ee483230d7b32ed7cce8`. The source-to-destination listing and individual digests are in [INVENTORY.md](INVENTORY.md).

## What stayed in place

The running `receipts` container mounts `/data/docker/data/receipts` at `/data`. Its Compose file is `/data/docker/2_home_service.yaml`. Its container ID and start time matched before and after cleanup. Docker reported `running` and a start time of `2026-11-25T10:22:38.81851068Z`.

The live database, media, recognition records, service configuration, prompts, and service backups stayed under that mount. Shared deployment files, Caddy, session originals, and unrelated backups remained in place.

The original evaluation source, selected photos, case files, reports, and test scripts remain at their historical paths. The source contains the database and media that several archived scripts read. The staged `deposit-review-api` binary is referenced by `deposit_review.py`.

Both top-level H Mart directories retain their original records. They mix OCR evidence with production reconfirmation inputs and mappings. The restaurant release directory retains its previous prompt, previous container information, and audit preparation script. These files document the earlier release and its rollback state.

## Uncertain items for a retention decision

Fourteen working directories have 13,222,380,420 logical bytes in total. This is the sum of file sizes and does not measure recoverable disk space. The directories contain historical run databases, recognition traces, or material from a failed attempt. The archive contains the selected fixtures and reports. Historical databases and traces remain at their original paths.

Each directory below is inside `/data/docker/receipt-ocr-evaluation-20261105/`. The open decision is whether the original run state is still needed for replay or diagnosis.

- `basalt-nvfp4-data/`
- `deposit-review-data/`
- `expanded-header-8e8b987b-data/`
- `hmart-prompt-data/`
- `hmart-prompt-retry-data/`
- `hmart-regression-data/`
- `hmart-wt-data/`
- `restaurant-release-data/`
- `retry-data/`
- `run-data/`
- `vision64k-active-data/`
- `vision64k-output32k-data/`
- `vision64k-run-data/`
- `vision64k-stable-data/`

Historical API logs, failure logs, and deployment rollback records also remain. They can contain evidence beyond the structured reports. The original evaluation source contains receipt photos outside the confirmed test set. I found no session instruction identifying those extra photos as reusable test samples.

## Paths removed

The duplicate `vision64k-data` tree contained 391 files, five directories including its root, and 900,112,731 logical bytes. Every relative path and file matched the retained `source` tree. I compared the retained hashes again after removal. The empty Python cache directory was also removed.

The 19 other files totaled 78,131 bytes. They include the superseded deposit deployment, restaurant deployment staging files, expired process and container markers, and compiled Python cache data. The deposit release used a different image from the running service. Its recorded rollback backup no longer exists.

Each of the following files has a verified copy in the NAS user’s existing Trash. The paired `.trashinfo` record stores its original absolute path. The table gives exact original and recovery paths.

| Removed NAS path | NAS Trash file |
|---|---|
| `/data/docker/check_deposit_data.py` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-00-check_deposit_data.py` |
| `/data/docker/deploy_deposit.py` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-01-deploy_deposit.py` |
| `/data/docker/receipt-deposit-deployed.json` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-02-receipt-deposit-deployed.json` |
| `/data/docker/receipt-deposit-prompt.toml` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-03-receipt-deposit-prompt.toml` |
| `/data/docker/receipt-deposit-release.json` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-04-receipt-deposit-release.json` |
| `/data/docker/receipt-ocr-evaluation-20261105/__pycache__/http_smoke.cpython-314.pyc` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-07-http_smoke.cpython-314.pyc` |
| `/data/docker/receipt-ocr-evaluation-20261105/basalt-nvfp4-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-08-runner.pid` |
| `/data/docker/receipt-ocr-evaluation-20261105/expanded-header-8e8b987b-results/container-name` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-14-container-name` |
| `/data/docker/receipt-ocr-evaluation-20261105/expanded-header-8e8b987b-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-09-runner.pid` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-prompt-results/container-name` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-15-container-name` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-prompt-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-10-runner.pid` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-regression-results/container-name` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-16-container-name` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-regression-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-11-runner.pid` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-wt-results/container-name` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-17-container-name` |
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-wt-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-12-runner.pid` |
| `/data/docker/receipt-ocr-evaluation-20261105/restaurant-release-results/container-name` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-18-container-name` |
| `/data/docker/receipt-ocr-evaluation-20261105/restaurant-release-results/runner.pid` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-13-runner.pid` |
| `/data/docker/receipt-restaurant-release-20261115.rCohB8Ik/deploy.sh` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-05-deploy.sh` |
| `/data/docker/receipt-restaurant-release-20261115.rCohB8Ik/prompt.toml` | `/home/zyin/.local/share/Trash/files/receipt-master-20261203T034437-06-prompt.toml` |


The following appendix lists every other removed path, including directories. [PROGRESS.md](PROGRESS.md) records all 416 exact paths before removal.

<details><summary>397 duplicate-tree and empty-cache paths</summary>

```text
/data/docker/receipt-ocr-evaluation-20261105/__pycache__
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/database
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/database/receipts.sqlite
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/0082550a-5f57-4680-89a6-a7c6df2bab8e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/010dd618-05ea-4beb-85ee-43b4560dd935.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/01382616-b69a-4960-8a0e-8b0573069864.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/0334e74b-e3ff-4566-8403-211a203c5f70.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/03eb6732-7d5e-412b-b5cc-29fa7d9301a0.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/049bd6f0-0021-4f40-b48b-2d7e9fa7a237.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/04aeb039-4ffe-4b76-b983-2685551df7ba.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/062cd792-7229-4090-9c5f-2c81af3777ab.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/0e7cc4a9-530f-4252-83b0-7ac743fb0a24.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/0eda877a-9939-4b86-91b3-22428a5d87f5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/0f4441ba-2ce7-4a4c-a826-d6f9a4afb7ef.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/10ff41dc-ec8b-416c-bc04-cd557fc86782.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1166990d-0e89-4cf2-901c-ca001fdbf0ca.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/11839a08-8e5e-4859-afc1-e7d1dbeb63c8.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1218dedc-0a62-468b-8997-6b00bf89f5ac.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/13b243b3-0b41-4ba3-9a52-b9b208899c3b.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/14a5467c-f66e-4673-a712-54c75174f796.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/14d0766f-0b39-492e-9444-838bd674d158.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/15444d51-1d5e-4f1d-aa5c-a1772e86dfbd.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1709eb89-683f-4a4d-bb6a-b89166664dc4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1a98b125-f8a9-4499-83af-dcd01805c7af.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1ad549ee-c918-4b99-bd9c-b438b2fe1379.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1afa136d-b473-4cd2-ba72-cb29daa4762d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1cb0c9fc-31c8-47a0-be37-72dea580cfa7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1cbdbbaf-7899-4f24-b1c8-b59a597ae2a4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1cf9c619-3b58-4d9f-b4a5-83d7304f4414.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1ed24d72-4db4-4f2e-94ee-5254d08bd8ce.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/1ffadbd3-2e29-471d-b4cc-195e4679e3e1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/22d5a44d-85b0-4ca0-a387-8722188e24f7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/22fcf0c9-8c32-4240-862f-8e3dc1bb5035.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/2389e4a1-7dc9-442a-8928-300f61f8f619.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/24b44bc7-a00e-431c-bed9-a649c7ab116e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/254c356a-bf0f-4d16-b702-72fcf9055c5e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/2557ae4a-32e0-47d3-9a68-f53a30aa12f3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/26897b6e-97c7-4500-b9e9-7a0b5b22c44f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/268c8271-08f4-47de-8032-c00f4a483529.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/27c68709-d808-46cc-8147-4ed6c8feae0f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/2869a944-70e2-428a-97e6-2601c3d51ed5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/28819b39-c147-44a8-8232-bea25b4784d3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/28bc429d-8cfd-47e6-a116-67f5e3db20a7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/28eb84d0-d2fc-4047-9d5b-86d99ac1f77d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/296f137d-148b-44a7-aaad-732b10fc80c4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/34633f16-7d07-43cf-a26c-d6d0d1b87d70.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/399f786e-a0ed-4e20-9cfa-3641004ff1fa.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3a06c8f8-51b8-4bf5-954f-ae07e7af3c8a.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3a935821-2db0-4b23-adde-4c40caa801e4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3b934fc5-b47c-4cd3-ae5f-16d61ddaf297.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3e1f330e-b58e-4601-94d5-08a03db5c1fb.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3e6fc961-28f5-448d-87ce-3ec4df2f74ed.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3f8fd0bc-44f8-4c41-b94a-b2bc5f952163.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/3fd2a8ff-6f66-4b78-84e9-9a0cb1cddf99.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4051430c-d73d-4a14-a48a-94b4288388ce.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/411427c4-f2bd-4d21-bf10-3255fe407b01.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4133d875-a60e-41fe-8530-87e995f65313.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/463ab419-38f4-45b8-a283-250d453e3d83.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4918e936-db6b-4329-9e13-a3ffa7437e12.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/494a4613-7f6f-47e0-93ec-15f52e0cf9f8.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/49676c3e-beb4-47c9-8f31-7e12cc545f76.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4b6e76cf-f6a5-4e4c-8121-7f61e168a361.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4e63d8d0-f67c-486c-9fa7-f8e97cfebd7c.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/4f02b89c-d1ca-4f1b-a8bf-cbbe6c876b73.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/518b19d9-5607-46b9-857b-610140211bab.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/51dc76e6-172c-4c69-a951-e86806ffbb72.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/559a4c4e-de79-4ab8-96c6-edc926728fd2.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/55bfa2bb-3002-46c9-bb77-3555609cd9a1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/57cadb45-8b64-4936-9f4a-b562ee9153b1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/5cd912c5-795e-4554-8128-cc14b1551833.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/5d24c15f-1d43-4836-9d29-7d4e929e9a9e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/609e8937-f938-41b6-b883-c5af12fc6605.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/6309c17f-169b-4187-880c-3c086bdba4db.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/63298ef2-7fb5-4a3a-a382-a27351e3f1ca.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/64f62843-1795-4a97-872b-b0444294f614.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/65738ae5-0ec2-4120-80c1-d0577d902479.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/659a353e-c018-4685-a54a-e6e80d234e17.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/661e1dc6-1c53-40fd-b490-33769114b6ba.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/663e0a2d-82c4-4925-a648-9efe56d8603b.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/667f3b5c-9e6e-4522-8bad-1087d607d053.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/66a699e6-47a0-44bd-92fd-3d65a0975059.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/673d2a12-2461-46bf-9202-cc6fd538bad1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/676b3025-b880-4b8e-bfde-a83c6e113f61.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/6877028d-2986-4e2c-8042-6c8f794b5355.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/6d5cd6d9-e967-4bdf-b166-3203312306b3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/6db9335c-36b9-47ce-80aa-39e1d69063fb.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/70255460-4f15-41e8-a2bf-da854121e0ae.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/70524616-9ce0-4ab8-966b-60b4da738cb2.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/705b1a8f-5567-4839-b5f5-00f5aae9b9b9.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/72ed0f77-123b-4cb6-8e7b-a02f89567a5e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/7438f080-8bc8-45de-a01a-c62e0c189247.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/7585745a-1473-4800-82a2-dfdb6d426915.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/773cd91d-b6f8-47eb-8ec6-8ff1a4e293d8.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/779c3fe0-6b4e-40cc-aafc-7520ddc63eff.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/78bfde51-2b51-4163-8190-efd14610d5f1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/7d2a7adc-3d6c-44e5-91a2-e28063abeb10.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/7e71e6de-169a-4703-8846-a042311c7dca.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/7edbc8f4-d56d-4493-8086-6f66058e205b.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8014cca1-5c0d-47d3-8951-43c8b8774dde.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/828e1ded-fd54-4163-b85a-9f01aef90a34.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8398089b-4582-4289-b810-8fa2f486f9d6.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/84aef425-1c9c-4ded-a639-3f068bf82307.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/84fbaea9-d69d-4438-9857-0d7bb30fffd8.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/86fc22e1-9f78-4dd2-9250-8b6bfc3e1607.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/870b200f-8a8b-4651-b4dc-7c8c9d16c982.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/875e0832-a6b5-4813-bcef-dbd675d0fa73.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/89282a81-ec27-4621-bd7c-138f7db862a1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8aa97b4f-1165-46d5-a49c-bd3f47f8fe37.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8b6fb78f-d39c-484a-84ea-c87dea4f381d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8ea02788-fac3-4c90-9b04-55a5bdbe63a9.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/8fa93739-986e-4925-9dc6-d31ec9c2a2e5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/90f89463-ced3-4da0-a962-644850e62a5e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/91219798-3d32-4421-af4f-bda61b2ec274.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/91c5cf21-4944-4af7-bae9-409528f3dc9a.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/9253e948-c45c-4869-be5b-b527b66366f9.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/93663a47-78ba-4772-b813-2ce4fc87b846.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/94d0f732-6588-4e2c-bc93-98f7984f75d2.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/96425963-48f9-4368-b55d-fba51d95322c.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/97048217-400b-4a79-ac10-a09a7d015571.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/979987cc-0b86-415d-b7ab-23631676d934.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/98d3a43d-9c98-4b25-8d57-ff95885c8f0a.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/98f0e3c1-7853-42d8-a6c8-0887e86d9c6f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/993f8838-29bb-4d53-a84b-0a3ae0228f6a.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/9dcf45a9-c854-4dc1-8946-60c5c78220fd.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a09a645f-5f4e-4329-9827-567804e488ff.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a0c36d50-d3c9-4179-be4b-6cdb5ed5514c.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a151e0fc-47f1-4bbf-b784-83c2f2f4deab.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a19c0394-e300-4d97-9ef3-f9c56b067d99.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a2ff9ab9-ca4a-46b2-bef7-b442086129bf.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a372990b-439b-487c-a0a7-f04a2ee620fe.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a4229c10-7418-4119-b52b-ffb84cdf5e90.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a42fb309-834c-4221-bf30-2728705b37b7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a74fa1ad-6050-4df3-9a75-bdd78246dc2d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a7e71cb4-f56a-47f1-a495-87aad4633e32.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a86ed648-db61-4b6e-a2a8-011cab5b491d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/a8c68a26-e77d-4344-9c83-9cc9497b7e28.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/aa5a9662-d27e-4736-8dca-2d572c34f995.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ac1597d2-42c1-4b49-a35c-f25528751226.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/acf609e4-0734-4929-a6f2-78e02ac7d6ce.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ad091405-e3e4-4bfc-a066-600b278d86bd.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/aea109e6-141b-400b-969b-cd9473a2f8d6.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b145f66d-1b04-4675-8ad6-a462828ceb0f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b29a2c69-6f9f-452e-8675-df97890e948f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b3a00222-9c77-4130-8f2b-3a77a6aee8c7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b41a0de0-33c7-4e80-89ab-da62493ae222.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b5df8252-5f20-4c37-907b-57d111513da4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b6d08fae-4645-4384-b9b1-68785a510596.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b75b017e-c5e2-4c1c-9a38-0f298486a4b1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b7f52039-7477-47f9-9520-953ace79fe45.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b879f705-9597-4b81-833e-3ef51714553d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/b9611995-0906-4322-bbb8-9ce8bab583eb.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/bea698b2-2de8-4b47-9717-7353bdad69e5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/bf1cef50-029e-4e8d-85bd-04fb6c1e14ae.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/bf9cfbee-8a52-4afd-986a-3952a56c196c.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c171abe8-9a49-41f4-a406-570c7cdad5d7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c1c26d14-b0f6-4a4c-a928-bea9f512ca02.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c23953d0-cedf-40e8-bdda-2010178c83ab.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c36555c5-d394-4b9f-806d-ce3a41e97778.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c45e02e4-cd28-40f5-809f-fffd4a29c380.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c52ce10f-060f-4ef1-ad22-cfc6fe04e4ae.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c5854857-35d7-4dcb-98e5-d7266e9c5a29.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c98723d8-9a1f-494c-9c48-1bd20bace2be.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/c9ed082d-ae8b-4e05-9853-83a68d32546f.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ca9e45d5-295f-4988-a34e-4ac480aca8ff.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/cbd03c48-4152-4a0d-bf2a-4b23471290c5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/cca3e4a6-1e9a-4477-a1b4-348ab55266f3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/d02411c7-3bc2-4031-abe0-ce325a11f167.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/d05da7ea-93ae-4768-9b49-0d47b6057b35.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/d6c44003-8995-4875-bcd5-ea7c36682677.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/d783ce85-e84a-4454-846f-e641d012eb09.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/dabb58cc-aed0-4a9f-a3ec-2e0ef52b5c9d.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/db5c4dac-faf3-4fd6-aff5-c10d762ab8c2.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ddd69923-388d-4f76-8499-b0c981b24ed1.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/de57b708-7545-463f-849d-413fbaaf52b8.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/df48b7c5-f909-423a-9557-dfb10009dec0.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/dfd5120f-e3be-4d8a-8022-04d67ede2143.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e21156e0-0fd6-428b-8cc2-5052e5356699.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e37723e1-bd75-4337-8418-00df8c6a1bc9.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e415ef17-62bc-4576-aa81-8308e322ea66.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e53ce9b4-9062-44c6-a78a-52d14ea812df.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e56a8998-2f4a-452f-9568-50ebca62f8d7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e6b91d16-ba7a-4f06-a270-832b307b6f99.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/e784aeda-2675-4b38-bd1b-8ecab1284162.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/eb73c48f-64d7-47f3-8fdf-99e6f01881d3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/eba4dd8d-5ebc-4b7a-bb7a-5abb81218338.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ebb7e92f-ba5e-4f25-9963-9febd467dd4a.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ecbe9326-0a57-4cd1-872f-f027ddf262d7.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ee1eb793-dc47-42c2-bcac-01de3baf3a6e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/eebf09e3-f173-4555-9a45-23bda5d3dd00.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/eecd67c6-90c2-4d7a-8007-1d2648735b29.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f16391a2-13ac-40e7-86fc-f9363a3de985.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f1ebe1f3-1630-4e62-837d-f712f8c5d7a4.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f297b78f-3bb2-4cb7-87fc-0710c2a8e301.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f63d801c-e0f3-4d84-b29f-c65bc8cdbdd3.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f7bf6334-2a07-41e5-9743-1f94521aa50e.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/f89dc361-041d-49c6-8685-de43db38f807.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/fa333b48-1fc6-4708-845d-f6bcaa9ba2e5.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/fed938ee-beb6-4c50-a8bd-61f853518857.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/derived/ff16360c-29de-4797-8867-553548107e27.png
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/015bc69f-ac4c-4489-90cf-528c73fab0e2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/03e50d44-9380-47a8-89e8-3cf2af20ede9.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/04070926-a194-465e-9683-500ca161f271.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/063c682e-aad9-4a83-ae79-b550f7d2c9b7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/06de2307-6df2-46cc-9f1e-abf61f55e5e2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/07fac367-174d-4279-a4db-bac0fc6282e0.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/082519a6-4f30-425c-ae80-b68bcf53bba5.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/088a1391-31d5-4268-aaf4-6086a7f74f84.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/0dd6c029-b6a6-4b27-9f67-03853cb55a55.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/0ea2d4b4-48ee-4487-a2a2-6ba4a3d041df.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/0eb37fbb-be82-4471-8b65-d06414d87670.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/0f032a37-af0d-45eb-8326-2cf4df29d9e3.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/0f826e30-b276-418a-b4e3-19eeb0702122.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1462e1ed-81f9-4006-8ef2-032e3a4e5eb8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/15ff6e2b-d080-46f8-a16b-399955e0d9ba.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/17efb8a0-72a9-4561-907c-47271debe7a3.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/18f0c3fc-dc30-41ef-8df8-e865ed67f98f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/194f012e-2ebf-4798-8523-7468518a81a2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1a318eef-38ec-4ac2-a7fa-581749d9970c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1b1aa740-c7f3-4672-a5ca-a0d2fbf30463.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1b69bcbc-bedd-4c34-b42b-3f47715133de.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1e36dece-c9c6-4760-8227-a3ba2d0b0525.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/1ea981e4-7204-4a7b-9c82-d4f65d70bd45.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2135b600-4742-49ca-830c-cd2ccb37c106.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/21e19d35-a78b-4535-ac89-fbeb96b58a0f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2371028c-5ebc-4661-801f-71d9e9200151.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2466c60a-28cc-4a7b-88c5-8ee60b101824.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/24cc6def-592e-4f4c-b956-9944f43c510e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/253bc784-4a58-4c15-b1b7-612af432eda4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2b2ae6c1-9b1e-4719-802d-3de510374641.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2b42bed9-e5bb-4ebc-829b-785b9701033a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2b9d8c52-e8f7-4072-9587-b8c878ffbfcb.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2c414d74-d797-441e-98f7-e230b97b1a7a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2cc97940-f44e-4eff-99d0-31aa3eacfb67.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/2fed9487-07c8-4b3d-8e12-970e0bd50eb8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/30b0d0a1-7a88-422e-bc7e-f13ad7199020.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/30c31b3c-d186-4187-9453-2ea76b960765.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/35be9531-007a-41d3-8e44-9f25670a1c05.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/37c17c46-c884-42c4-bc1d-be7beb5dbc72.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/386407f0-8eec-40d8-84fc-7e5819744cc6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/38b5ad88-10c0-4120-8bb4-1008b92554a2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/38c808d5-9735-4d62-bd1c-012c6a25c28b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/3909fcc1-fdba-4ffa-90db-8414d0d956e8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/3a11fb4c-326b-4cfb-b2a4-c4eb2fde48da.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/3be4d3b0-0fe9-4b1b-a7ba-f8b9ff5a4a53.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/3d8fc673-2cbb-470e-8eb4-0d00273eb64a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/40f236b3-b1fa-4fd7-93fd-971017d6ce9f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/435cbc32-78de-4239-8f5e-9630453809f4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/43ce7f4a-2ddd-4585-bf6c-fc78c998c317.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/44afb76a-ecd7-4f8f-8f91-8f0f190f6b8c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/467e6f3b-d2f8-487e-92c8-436ba59bf591.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/475831ce-e8b8-4c29-9896-56036c5e6e5a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/4865ab41-ce85-4340-b866-e529749f7d1c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/4bd127d4-0cef-49d0-b4a6-d52ef7348de8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/4e02829c-06e5-48c7-a10d-801d61c265c6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/4e3525e7-31ff-4e4c-af97-796d91c3fa04.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/5a529681-8c87-4a20-baba-633876560e40.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/5c4cdef6-35d7-4d68-850c-b631bd83b14d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/5d5ebbcf-e0ae-45bc-ac98-829264bbcbaa.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/5fcfeac3-21e0-4ba9-984c-e88ee762c31b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/60f1a35d-ddc6-400d-afa8-bffc6cea6b5d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6369e6f0-18fb-4b9f-a68e-f7537be7dab4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/65cca1d9-8452-4fad-a7d3-2598585b548b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/66249e48-0b62-4765-9935-c638c66563a0.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/667132c8-9843-42fa-af44-83c20ff9c7a7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/67dcc1ea-37ed-4628-9d63-f288807865a9.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6805e9c9-e022-4bdd-8d10-d69601e03cc2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/69f30300-cb3c-4b0d-b1bb-197336525298.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6acc8aa8-9bdf-4c99-81ca-50aad3ad2d7d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6b626e4e-1656-4f03-a7c6-41f73c370cd6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6bd61ec0-425a-40c1-9f5c-5b0b6392afef.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6c5770e1-f4e9-4b19-8d56-2cac15d06c3a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6e016f18-cc83-4baf-a24c-548ce97ddbbe.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6e528165-3877-4158-9d48-ea22a7776606.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/6eb5cb3e-fb36-4410-9a59-83d8d6d3ffbb.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/71064a86-4cd2-49ab-906b-fcffe209c59e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/71e9e4ea-ab92-4407-aa7a-177b2705b365.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/71f53799-d08f-4839-bcff-3fe594dfde94.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/724016ba-eb1b-42f0-99b4-9b56e36e7151.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/729b75ec-c45e-44db-bc37-27e1e2e14182.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/74b693ea-2a36-4ac6-a56b-923aa9ab1396.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/76deaee3-69f0-458b-add1-6bef2aa0045c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/76fad51a-92a0-435a-b48a-74556716219f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/772c138e-6428-4512-b5fb-d5759cec8dcf.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/78384e96-2daa-490f-98e8-5523c06a57bc.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7a6a9cf8-1b9f-4652-8f47-fa8023f8071a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7ac19daa-2dd6-47a4-810d-148f4001fc88.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7ca2994f-487f-4984-b134-5181e9eb4d36.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7d772e42-046d-4976-8cb9-2564afe6af86.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7e66169d-5002-404e-bfb5-09d9c23b55f8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/7fd882f7-0ac8-456f-8f74-5d6fb37b7361.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/800986a6-bbe8-4ee7-ba12-cddcf850e4dd.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/80250610-d452-466d-b6d3-e6db86994f77.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/82f1fbf0-7c39-4c0b-933e-132a8346e323.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/85c35efe-66e9-46fc-8ff6-9bd8f657c47d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/888f96b4-6c26-4268-99c5-75cfb56c3d2a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/890d7ffd-141b-4321-8316-2a807284aeb0.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/8be9b16a-2f78-4645-b031-2c6ffffb8389.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/8cd54918-38c3-40e5-b301-dd5968397874.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/8e3dddb0-c89e-4ad7-9ff1-c3b0fa81457d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/8ecf4f17-2654-410e-8b7d-1e46bc1486fe.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/8f9a9e46-127b-4e80-9ad0-4ccb1f58f110.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9003e358-7434-4f8c-bf31-6498c67fcad8.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9080bca4-e4d5-409a-b29f-97232c9dd22d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9089017d-1c45-4d8e-82c8-7f7d09eb19fa.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/92d4aa1e-3afc-4b53-82a2-e213fed01f88.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/97e5eed9-5d37-44d3-9ea2-8c530e070a80.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9863ad97-f8e3-49fd-9c36-7f4451b48c81.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9b212a28-3e9a-4b78-9fd4-64a21fd5dc9e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9b7526d7-9ea0-439a-8b8f-8d760351931e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9d11b780-1b4b-49e1-a638-d56846319a9f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9e8ef29b-10d8-4a71-a6ef-f84bb0fcbbb3.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/9ed1b874-1f26-46ef-8a99-32c393112cb6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a0d9aea8-9976-4b40-9d8c-773322d3d0f9.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a2991748-9d72-47f7-b5f9-77722eac4933.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a4c2bda0-78cc-4ed3-835b-1619b4da5c24.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a68ecb90-aa61-4769-bbb3-f9168e65c9ad.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a7241806-01de-4598-bfe6-1943e9fe268e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a8ddc4b3-7838-4478-90de-db7981e93f0b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a9768b94-7906-481b-834a-3c8860d4ad5b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a98c9a03-edce-48cc-bdde-3301f3956e9c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/a9f02a7c-9334-455f-84d7-4eb585b3b675.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/aa33c487-4beb-48ea-9187-43a38184ba8d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ace91c91-43be-48ca-ac46-24b33e42129a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/aefc85e7-a372-49c7-9722-7d548d760cfa.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b016d729-1ed4-43e9-9d4a-8f3e4a1077b4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b0e93e77-f2c9-4dd1-956b-8822036b0aee.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b14826a6-2741-4763-b60f-5c9cbc4ee6b7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b1501022-7a90-4357-a80b-75fa61a41480.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b27ef544-bdbe-4c6f-b4ee-0f5f72680ccf.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b34b2f3c-2bae-4a64-bb7d-7e8905e796c3.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b5865f21-0406-48ba-9342-3112302d4251.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b77190a0-182c-4239-a93e-1e6275548394.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/b94db2c0-076e-4960-b9c4-d47d57796ec6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ba65f3d2-efc4-4c80-ba02-3b9eeb3dbaeb.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/bb207264-2168-437d-873f-d72888d278d2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/be137ce5-f0ca-4ec9-a644-530c802604b1.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/be3d109e-2517-4d4f-9d92-b57efadd6ae7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/be80f46e-dd7f-4d6f-955b-be799e9815cd.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/bf3b9559-4b30-4e1a-85e9-a6b8565a76df.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c284ef37-7c96-4549-aa36-3d585864e26b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c4038cf5-5474-4754-89cd-e2d2c52d5b6f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c428a62e-7e04-4faf-b0f3-ff9dfebdf651.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c500ed9d-c3c3-46a9-8f48-b574648bfe45.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c560e5b3-280e-4804-9764-f264fb83baac.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c5d525e8-a820-437b-a596-3d7dec85f60f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c83dda8f-ddce-4520-9f75-7a0c4fcb3b5b.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c9c972db-2b69-4414-b43c-f8b7c2525da7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c9db7efd-51a0-4fb4-a2ed-86cca819ab87.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/c9efc934-2b94-4c18-a226-f51eb5c0dd62.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/cce4309d-5a75-4abf-a4e1-35d8fa973919.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/cd6c4a15-c407-46e2-a711-59f205d49c2a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/cd9394df-d21e-41e4-a01d-010b75e570d2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/cddb45dd-84d0-41a8-80d6-602045d2ed2f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d0478004-b593-414b-b363-beac5a36dfb0.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d05fa894-7866-43ed-870f-6f2ce750ed02.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d0936cc7-aa46-433b-92c8-5e6fb03c4394.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d1c60ae2-11e7-4924-afc1-c2d038a34ff4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d20b4780-05fd-4347-b86d-aa6f990a5a2c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d3686568-3f4a-43fc-9b57-5e0ab73285c6.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d3d842de-2c2f-4740-8081-3374a26d623d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d6598d58-a9e4-4ad7-94f8-40435974ac8e.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d912f4fc-d833-4f8a-bee9-266e66552ec4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/d93eec94-89df-4883-bf2a-ab7cef73a09d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/dabfa548-4361-4689-9d28-7c2fd1dd7039.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/dd7b73ea-172a-4f24-972f-5079a6d183c2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/dda497fd-e784-4fff-91f7-05d02b7f0336.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/de3adcb7-0bfe-4318-9e79-99b1b395f98a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e0bbcd8d-3e30-42ec-870f-2d79f3bd1358.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e1da6d71-ecd1-4957-9a43-b90dd305116a.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e2cb0e64-dc14-469c-aa40-52caa6ca3c9f.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e2dab378-50dc-4d4d-8bac-28abff305cd2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e6d6b8f6-8457-497b-83b4-06639e099738.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e6ea01b1-03d5-46ec-9410-391a3abcd0ee.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e918c2fb-6cec-498e-9e2b-4082896d0870.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/e9f6a561-bf21-4cb0-92d8-2f0e3f1ea642.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ebfebe46-26df-4dd0-b9eb-0fbed41708a2.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ec24e0ed-c709-429e-bb75-16a24d381fe4.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ecb6ef74-c7f5-4798-ad61-6736a612cc24.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/ed5874ed-107e-4584-9801-8a66d4a9f7de.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/eedcd407-7db4-46a4-a5fa-531e83a630c5.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f0ccfdcc-44d3-483b-8a41-fa994acd7c63.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f294f1d0-b991-461f-be86-af2729568e42.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f5ac84bd-1345-4794-bcf7-1d260e6d837c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f9014338-c541-490f-b682-750ddb511d5d.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f98b05cc-224d-47df-a5cd-b475397527e1.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/f9b7c665-d1ac-4b3d-b0d4-2f0793f03bc1.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/fab7a81a-034b-42d4-ad22-f716f95ab0a7.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/fb2b2923-15e7-45ba-9d92-d6906da33d4c.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/fbd7120c-32f9-4e4d-ae7d-b13934e53116.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/fc98a828-465d-4d3c-8786-3def44cfc2d9.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/media/originals/fecae9b0-87e0-4097-bc39-a51d554d18af.jpg
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/prompt.toml
/data/docker/receipt-ocr-evaluation-20261105/vision64k-data/snapshot-metadata.json
```

</details>


## Approved deletion of 14 historical directories, 2026-12-03

The backup dependency triggered the mandatory stop before deletion. All 14 approved directories listed under “Uncertain items for a retention decision” still exist. The evaluation directory contained 29 other entries at both observations. This task removed zero paths and freed zero bytes.

On the NAS, line 4 of the archived `scripts/hmart-wt-results/run.py` sets its root to `/data/docker/receipt-ocr-evaluation-20261105`. Line 15 reads `hmart-regression-data/prompt.toml` under that root. The file exists inside one of the approved directories. Deleting that directory would break this read.

Docker reported 24 running containers. The `beszel-agent` container mounts the NAS directory `/data` read-only at `/extra-filesystems/data__NAS-data`. That mount includes all 14 directories. Mount inspection shows visibility. It does not establish that a process opened a target file.

The `receipts` container mounts `/data/docker/data/receipts` at `/data`. Both inspections returned the same container ID, status, and start time.

| Property | Before and after the stop |
|---|---|
| Container ID | `6e93b9017a30604e17de3b036aa879b31c276aa4b4a662705be3fae8a6f15b88` |
| Status | `running` |
| Start time | `2026-11-25T10:22:38.81851068Z` |

All paths in the backup index and checksum manifest resolved inside `/data/docker/backups/receipt_master`. The backup contained no symbolic links or regular files with multiple hard links. From the backup directory, `sha256sum --check --status SHA256SUMS` passed twice for all 82 entries. Those checks cover the archived files. The script still reads the external prompt.

| NAS filesystem `data` at `/data` | Initial reading | Final reading |
|---|---:|---:|
| Size in bytes | 57,862,709,837,824 | 57,862,709,837,824 |
| Used bytes | 39,063,370,727,424 | 39,063,372,824,576 |
| Available bytes | 18,799,339,110,400 | 18,799,337,013,248 |
| `df -h` size / used / available / use | 53T / 36T / 18T / 68% | 53T / 36T / 18T / 68% |

Available space on the filesystem decreased by 2,097,152 bytes between readings. No deletion command ran.

## T61. Live prompt comparison and cleanup, 2026-12-03

The running `receipts` service uses a later version of the historical prompt. The cleanup removed all 14 approved directories from the NAS. All 29 other entries under the evaluation directory kept their names and filesystem identities.

### Which prompt the service uses

Docker identified `/data/docker/2_home_service.yaml` as the Compose file for `receipts`. The running process was `/app/receipt-backend-api --data-dir /data`. Docker showed a single mount from `/data/docker/data/receipts` to `/data`. The backend reads `prompt.toml` from that directory during startup (`src/backend_api/src/lib.rs`, line 78). The live file predates the current process.

| NAS file | Device / inode | Bytes | Raw SHA-256 |
|---|---|---:|---|
| `/data/docker/receipt-ocr-evaluation-20261105/hmart-regression-data/prompt.toml` | 40 / 1860061 | 22,538 | `4bac8b17f231ae4789690b167b9e2c0636ff36a129dbf26d64a4f25a46c456d0` |
| `/data/docker/data/receipts/prompt.toml` | 40 / 1860707 | 23,970 | `ddda12dcab7abb76cd62078d426078fab26cfd6c6e54ea14419757ce28fe012c` |

The container path `/data/prompt.toml` matched the live host file by device, inode, size, and hash. The historical file had a different inode and hash. Parsing both TOML files showed changes to four instruction fields beyond comments and whitespace. Configuration values are redacted.

- Both files contain the same receipt instructions, reference-logo matching instructions, and names and aliases for all six stores. Four store prompts match exactly.
- The live logo instructions add guidance for printed Dunkin branding. The general instructions retain the historical wording and add guidance for bottle and container deposits.
- The live H MART instructions revise how to extract product and discount names. They also clarify how to preserve weight, unit price, and the printed amount.
- The live Hualian instructions retain the historical wording and add guidance for distinguishing bottle deposits from product weights and charges.

The historical file dates to November 14 UTC and the live file to November 15 UTC. The running process, mount, and rule comparison establish that the live file supersedes the historical version. The archived harness still names the historical path in `scripts/hmart-wt-results/run.py`. The cleanup left that script intact and copied no prompt into the backup.

### Removal and verification

Before removal, the live mount shared no filesystem object with any target. None of the targets contained a nested mount. The backup under `/data/docker/backups/receipt_master` contained no symbolic links or files with multiple hard links. All 65 path references examined in `index.json` resolved inside the backup.

The cleanup removed these exact paths at 09:28 UTC. The subsequent inspection found all 14 absent.

```text
/data/docker/receipt-ocr-evaluation-20261105/basalt-nvfp4-data
/data/docker/receipt-ocr-evaluation-20261105/deposit-review-data
/data/docker/receipt-ocr-evaluation-20261105/expanded-header-8e8b987b-data
/data/docker/receipt-ocr-evaluation-20261105/hmart-prompt-data
/data/docker/receipt-ocr-evaluation-20261105/hmart-prompt-retry-data
/data/docker/receipt-ocr-evaluation-20261105/hmart-regression-data
/data/docker/receipt-ocr-evaluation-20261105/hmart-wt-data
/data/docker/receipt-ocr-evaluation-20261105/restaurant-release-data
/data/docker/receipt-ocr-evaluation-20261105/retry-data
/data/docker/receipt-ocr-evaluation-20261105/run-data
/data/docker/receipt-ocr-evaluation-20261105/vision64k-active-data
/data/docker/receipt-ocr-evaluation-20261105/vision64k-output32k-data
/data/docker/receipt-ocr-evaluation-20261105/vision64k-run-data
/data/docker/receipt-ocr-evaluation-20261105/vision64k-stable-data
```

Before and after removal, `sha256sum --check --status SHA256SUMS` passed for all 82 manifest entries, including all 32 sample files. Both container inspections returned ID `6e93b9017a30604e17de3b036aa879b31c276aa4b4a662705be3fae8a6f15b88`, status `running`, and start time `2026-11-25T10:22:38.81851068Z`.

### Disk space

Before removal, `du -sb` measured 13,222,380,420 apparent bytes across the targets. Their allocated space totaled 13,090,599,936 bytes. The following readings cover the ZFS filesystem `data`, mounted at `/data` and holding `/data/docker`.

| Measurement (UTC) | Total bytes | Used bytes | Available bytes | `df -h` size / used / available / use |
|---|---:|---:|---:|---|
| Before removal, 09:28:08 | 57,862,709,706,752 | 39,063,445,438,464 | 18,799,264,268,288 | 53T / 36T / 18T / 68% |
| After verification, 09:28:17 | 57,851,969,667,072 | 39,052,133,924,864 | 18,799,835,742,208 | 53T / 36T / 18T / 68% |
| Follow-up, 09:28:33 | 57,850,334,281,728 | 39,050,358,292,480 | 18,799,975,989,248 | 53T / 36T / 18T / 68% |

From the first to the last reading, used space fell by 13,087,145,984 bytes (12.19 GiB). Available space rose by 711,720,960 bytes (678.75 MiB). The reported total also fell by 12,375,425,024 bytes, which accounts for the difference between the two changes.
