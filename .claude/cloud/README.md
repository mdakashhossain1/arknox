# Cloud setup (claude.ai/code)

1. Choose repository `arknox`, branch `cloud-setup`.
2. Environment settings, setup script: `cd arknox && bash .claude/cloud/setup.sh` (adjust the folder if the clone path differs). Network access: full.
3. Environment variables: `STAFF_SECRET_KEY`, `STAFF_SECRET_KEY_ID=1`, `ADMIN_URL=http://localhost:5174`. Use a new test key.
4. Optional: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`; `GSC_CREDENTIALS_JSON`, `GSC_SITE_URL`.

Refresh `home/` from your computer after changing local skills: copy them again, then `node .claude/cloud/export.js`.

Not carried over: local database rows, browser sign-ins, the Android emulator and `adb`, Windows-only logging hooks, the Docker MCP gateway, and the git-ignored folders.
