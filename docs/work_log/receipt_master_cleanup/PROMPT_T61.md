# Task: compare historical prompt.toml to live receipts deploy; delete 14 dirs only if integrated

Work via `ssh nas`. Append timestamped entries to ~/receipt_master_cleanup/PROGRESS.md. After finishing, append a new section to ~/receipt_master_cleanup/REPORT.md (do not erase earlier sections).

Never print secrets, API keys, tokens, or credentials. If a toml/config contains them, redact in all logs and the report (say "redacted" and describe non-secret structure only).

## Part A — Is the historical prompt already in the current deployment?

Historical file that previously blocked deletion:
`/data/docker/receipt-ocr-evaluation-20261105/hmart-regression-data/prompt.toml`

This file is referenced by the backup script `/data/docker/backups/receipt_master/scripts/hmart-wt-results/run.py` (absolute historical path). Do not copy this file into the backup in any case for this task.

Compare that historical prompt.toml against the LIVE receipts / receipt_master deployment on the NAS:
- Compose is typically `/data/docker/2_home_service.yaml`
- Live data/config typically under `/data/docker/data/receipts`
- The prompt.toml or equivalent prompt config that the running `receipts` container actually uses
- Also check sibling current-release prompt files if the live service reads them from elsewhere under `/data/docker` (not the 14 historical work dirs, not the evaluation scratch trees, unless the running service clearly mounts/reads them)

Be precise in the report:
- identical file (same inode/path) vs
- same content (byte-identical or equivalent after ignoring comments/whitespace if you also state raw hash comparison) vs
- a later evolved live prompt that already superseded / incorporated those rules vs
- not present / substantially different / inconclusive

Do not treat “some other historical copy exists” as integration. Integration means the live running deploy already contains this prompt, or a successor prompt that replaced it and is what the receipts service uses now.

## Part B — Decision

### If it IS already integrated (live service has this prompt or a successor that replaced it):
Delete EXACTLY these 14 directories under `/data/docker/receipt-ocr-evaluation-20261105/` and nothing else:

1. basalt-nvfp4-data
2. deposit-review-data
3. expanded-header-8e8b987b-data
4. hmart-prompt-data
5. hmart-prompt-retry-data
6. hmart-regression-data
7. hmart-wt-data
8. restaurant-release-data
9. retry-data
10. run-data
11. vision64k-active-data
12. vision64k-output32k-data
13. vision64k-run-data
14. vision64k-stable-data

Do NOT copy prompt.toml into the backup.

Before delete, re-confirm:
- None of the 14 is mounted or in use by the receipts *business* container (the `receipts` service). The receipts container should only use `/data/docker/data/receipts` (or whatever its actual live mount is).
- IGNORE the known historical absolute path in backup `scripts/hmart-wt-results/run.py`.
- IGNORE `beszel-agent`’s whole-disk read-only `/data` mount. The user already said to delete if the prompt is in the live deploy.
- Backup `/data/docker/backups/receipt_master` remains self-contained for index.json / SHA256SUMS / sample files (no symlinks/hardlinks into the 14 dirs).
- Record receipts container ID, status, start time before deletion.
- Record `df -h` and `df -B1` (or byte-precise used/avail) for the filesystem holding `/data/docker` BEFORE deletion. Optionally `du -sb`/`du -sh` of the 14 dirs.

Delete only those 14 absolute paths. No wildcards that could expand further. No `--remove-orphans`. Do not stop/restart any container. Do not touch Caddy, the backup (except checksum verify), live receipts service data, top-level H Mart dirs, restaurant-release top-level dir, untracked photos, other evaluation files, previous Trash, or unrelated services.

After delete:
- Verify all 14 paths are gone; siblings under `receipt-ocr-evaluation-20261105/` remain.
- `sha256sum --check` (or `--check --status`) on `/data/docker/backups/receipt_master/SHA256SUMS` must still pass.
- receipts container ID, status, and start time unchanged.
- Record df AFTER and report freed space (before vs after, and du of what was removed if recorded).
- Update REPORT.md with the comparison evidence (redacted), exact deleted paths, df/freed space, checksum result, container unchanged confirmation.

### If it is NOT in the current deploy:
Do not delete. Report clearly where the live prompt lives, how it differs (no secrets), and leave the 14 dirs in place.

### If comparison is inconclusive:
Do not delete. Report the evidence and what is missing.

Exit cleanly. Leave no background processes of yours. Do not kill or interfere with any existing `assistant` processes (unrelated momento_refactor/run_al16_cpu_assistant job).
