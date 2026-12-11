# Task: receipt_master cleanup on NAS (/data/docker)

User (Zhuo) request: On the NAS, /data/docker has many receipt_master-related JSON files, data, and scripts. Keep only the test cases and samples used to verify OCR, and organize them into `backups/receipt_master`. The user previously handled this in ChatGPT Desktop sessions. FIND THOSE SESSIONS FIRST, use them to decide what to keep and the layout, then organize.

Keep a progress log at ~/receipt_master_cleanup/PROGRESS.md (append timestamped entries as you go). Final report at ~/receipt_master_cleanup/REPORT.md.

## Step 1: find ChatGPT Desktop sessions (READ-ONLY on originals; never modify/delete session data)
PRIMARY source = THIS Arch box (user zyin). Search most thoroughly here first:
- ~/.config/ChatGPT*, ~/.config/chatgpt*, ~/.config/*openai*, ~/.local/share/*chatgpt*, ~/.local/share/*openai*, ~/.cache/*chatgpt*
- Electron/Chromium profile storage: IndexedDB, Local Storage, Session Storage, leveldb, SQLite, Cache
- flatpak ~/.var/app/*, snap ~/snap/*, AppImage data dirs, and any exports (conversations.json, chat exports, markdown) in ~/Downloads, ~/dev, ~/Documents, ~/ etc.
- Use find/rg/strings on `receipt_master`, `receipt`, `ocr`, `/data/docker`, `backups/receipt_master`.
SECONDARY source = the user's MacBook (only if Arch yields too little). Do NOT run ssh from here unless an ssh host to the Mac already exists in ~/.ssh/config; otherwise report that the Mac was not searched and list what you'd need. (Parent can copy Mac files to Arch read-only on request.)
Write what was searched and found (session titles/dates/paths) into REPORT.md.

## Step 2: determine from sessions
Which files are OCR verification test cases & samples; the intended layout under backups/receipt_master; what is leftover receipt_master json/data/scripts vs the live running service.

## Step 3: inventory on NAS (`ssh nas`, work path /data/docker)
Inventory receipt_master-related files (json, data, scripts, samples, receipt images). Save inventory to ~/receipt_master_cleanup/INVENTORY.md. Confirm the exact destination path for `backups/receipt_master` from the existing NAS layout and the sessions (could be /data/docker/backups/receipt_master or elsewhere). Do not guess and do not overwrite anything existing.

## Step 4: organize
Copy OCR test cases and samples into backups/receipt_master with a sensible layout (e.g. cases/, samples/, expected/, scripts if they are test-harness scripts). Copy first, verify (file counts + checksums), then remove only clearly identified leftovers (non-test, non-live receipt_master clutter). 

## Critical constraints
- Do NOT touch the running receipt_master Docker service, its compose/deploy files needed to run, Caddy, or live production databases/data the service needs.
- Do NOT delete anything you are unsure about. Leave it and list it in the report.
- No `--remove-orphans`. Do not touch unrelated services in /data/docker. Do not clobber unrelated backups.
- Never print signing keys, credentials, secrets, tokens (including from session data).
- Before any deletion, write the exact list of paths to PROGRESS.md and make sure the copy is verified.
- Do not stop/restart any docker container.

## Report (REPORT.md) must contain
1. Sessions found (titles/dates/paths) and what was searched (Arch first, Mac status).
2. What was copied where (destination path, layout, counts).
3. What was left in place and why (live service data etc.).
4. What leftovers were removed (exact paths) — or none.
5. Anything uncertain left for the user to decide.
When finished, exit; do not leave background processes.
