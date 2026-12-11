# Task: delete 14 approved historical work directories on the NAS

The user has explicitly approved deleting EXACTLY these 14 directories under `/data/docker/receipt-ocr-evaluation-20261105/` on the NAS (~13.2GB logical size previously reported):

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

Full paths are `/data/docker/receipt-ocr-evaluation-20261105/<name>/`.

Append timestamped entries to ~/receipt_master_cleanup/PROGRESS.md as you go. After finishing, UPDATE ~/receipt_master_cleanup/REPORT.md with a new section for this deletion (do not erase the earlier cleanup report; append/update). Also write a short summary of this step into PROGRESS.md.

## Before any deletion (mandatory checks)
1. Confirm each of the 14 paths exists as a directory and nothing else is included. Do not expand the list.
2. Confirm NONE of them is mounted by or in use by a running container (especially the `receipts` container). Check `docker inspect` / mounts / `lsof` / `fuser` as appropriate via `ssh nas`. If ANY of the 14 is in use by a running container, STOP and report; do not delete any of them.
3. Confirm `/data/docker/backups/receipt_master` is self-contained and does not reference files inside these 14 directories (index.json, scripts, SHA256SUMS paths, symlinks, hard links). If the backup depends on any of them, STOP and report; do not delete.
4. Record the running `receipts` container ID, status, and start time. These must stay unchanged.
5. Record `df -h` (and `df -B1` if useful) for the NAS filesystem that holds `/data/docker` BEFORE deletion.
6. Optionally record the on-disk size of the 14 dirs (`du -sb` or `du -sh`) for the report.

## Deletion
- Delete ONLY these 14 directories. Nothing else.
- Do NOT touch: the backup at `/data/docker/backups/receipt_master`, the receipts service or its live data (`/data/docker/data/receipts`, compose `/data/docker/2_home_service.yaml`), Caddy, the top-level H Mart directories, the restaurant-release top-level directory, untracked photos, evaluation source/scripts/reports/cases still at historical paths, Trash from the previous cleanup, or any unrelated service under `/data/docker`.
- No `--remove-orphans`. Do not stop/restart any container. Do not print secrets/credentials.
- Prefer a safe removal (e.g. `rm -rf` only after the checks pass, scoped exactly to those 14 absolute paths). Do not use wildcards that could expand further.

## After deletion
1. Verify all 14 paths are gone and that sibling files/dirs under `receipt-ocr-evaluation-20261105/` still exist.
2. Re-run `sha256sum --check` (or `--check --status`) on `/data/docker/backups/receipt_master/SHA256SUMS` from that directory. It must still pass. Record the result.
3. Confirm the `receipts` container ID, status, and start time are unchanged vs the pre-deletion record.
4. Record `df -h` / useful `df` AFTER deletion and report freed space (before vs after).
5. Update REPORT.md with: what was deleted (exact paths), pre-checks, df before/after and freed space, backup checksum result, receipts container unchanged confirmation, anything unexpected.
6. Exit cleanly. Leave no background processes of yours.

Do not kill or interfere with any existing `assistant` processes (there is an unrelated momento_refactor/run_al16_cpu_assistant job).
