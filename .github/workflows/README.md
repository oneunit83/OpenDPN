# OpenDPN CI/CD

## Workflows

| Workflow | Trigger | Purpose |
|----------|---------|---------|
| `build.yml` | Push to main, tags, PR | Full matrix build (Linux x64/ARM64, Android) |
| `release.yml` | Push tag `v*` | Create GitHub Release with all artifacts |
| `pr-check.yml` | Pull Request | Fast lint & test check |

## Secrets

No secrets required for basic builds. For publishing to Play Store or other stores, add:
- `PLAY_STORE_SERVICE_ACCOUNT` — JSON key for Google Play

## Manual trigger

You can trigger build manually via GitHub UI:
Actions → Build OpenDPN → Run workflow

## Artifacts

After each build, artifacts are available for 30 days in the Actions tab.
