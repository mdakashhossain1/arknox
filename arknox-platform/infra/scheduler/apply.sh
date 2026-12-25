#!/usr/bin/env bash
# Prints the gcloud commands that create or update the Cloud Tasks queue and the Cloud Scheduler
# jobs described by the JSON files next to this script. Nothing runs unless --apply is given.
#
#   API_URL=https://<cloud run url> infra/scheduler/apply.sh            # print only
#   API_URL=https://<cloud run url> infra/scheduler/apply.sh --apply    # run them
#
# Optional: PROJECT, LOCATION, SERVICE_ACCOUNT, CLOUD_TASKS_AUDIENCE (default: API_URL),
# BACKUP_SERVICE_ACCOUNT.
set -euo pipefail

apply=0
case "${1:-}" in
  "") ;;
  --apply) apply=1 ;;
  *) echo "usage: $0 [--apply]" >&2; exit 2 ;;
esac

command -v jq >/dev/null || { echo "jq is required" >&2; exit 1; }

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project="${PROJECT:-youtube-embedder-495514}"
location="${LOCATION:-asia-south1}"
api_url="${API_URL:-https://arknox-api-PLACEHOLDER-el.a.run.app}"
api_url="${api_url%/}"
audience_base="${CLOUD_TASKS_AUDIENCE:-$api_url}"
audience_base="${audience_base%/}"
service_account="${SERVICE_ACCOUNT:-arknox-scheduler@$project.iam.gserviceaccount.com}"
backup_account="${BACKUP_SERVICE_ACCOUNT:-arknox-backup@$project.iam.gserviceaccount.com}"

if [ "$apply" -eq 1 ] && [[ "$api_url" == *PLACEHOLDER* ]]; then
  echo "refusing to apply with a placeholder API_URL" >&2
  exit 1
fi

run() {
  printf '%q ' "$@"
  printf '\n'
  if [ "$apply" -eq 1 ]; then
    "$@"
  fi
}

exists() {
  [ "$apply" -eq 1 ] && "$@" >/dev/null 2>&1
}

queue_file="$here/queue-arknox-jobs.json"
queue="$(jq -r .name "$queue_file")"
queue_args=(
  "--max-attempts=$(jq -r .maxAttempts "$queue_file")"
  "--min-backoff=$(jq -r .minBackoff "$queue_file")"
  "--max-backoff=$(jq -r .maxBackoff "$queue_file")"
  "--max-doublings=$(jq -r .maxDoublings "$queue_file")"
  "--max-retry-duration=$(jq -r .maxRetryDuration "$queue_file")"
  "--max-dispatches-per-second=$(jq -r .maxDispatchesPerSecond "$queue_file")"
  "--max-concurrent-dispatches=$(jq -r .maxConcurrentDispatches "$queue_file")"
)
echo "# Cloud Tasks queue (retries come from here; the app marks a job failed after 5 tries)"
if exists gcloud tasks queues describe "$queue" --location "$location" --project "$project"; then
  verb=update
else
  verb=create
fi
run gcloud tasks queues "$verb" "$queue" --location "$location" --project "$project" "${queue_args[@]}"

echo
echo "# Cloud Scheduler jobs"
for file in "$here"/arknox-*.json; do
  name="$(jq -r .name "$file")"
  if exists gcloud scheduler jobs describe "$name" --location "$location" --project "$project"; then
    verb=update
  else
    verb=create
  fi
  common=(
    "--location=$location" "--project=$project"
    "--schedule=$(jq -r .schedule "$file")"
    "--time-zone=$(jq -r .timeZone "$file")"
    "--http-method=$(jq -r .httpMethod "$file")"
    "--description=$(jq -r .description "$file")"
    "--attempt-deadline=$(jq -r .attemptDeadline "$file")"
    "--max-retry-attempts=$(jq -r .retry.retryCount "$file")"
    "--min-backoff=$(jq -r .retry.minBackoff "$file")"
    "--max-backoff=$(jq -r .retry.maxBackoff "$file")"
    "--max-doublings=$(jq -r .retry.maxDoublings "$file")"
    "--max-retry-duration=$(jq -r .retry.maxRetryDuration "$file")"
  )
  if [ "$(jq -r '.auth // "oidc"' "$file")" = "oauth" ]; then
    job="$(jq -r .runJob "$file")"
    uri="https://run.googleapis.com/v2/projects/$project/locations/$location/jobs/$job:run"
    run gcloud scheduler jobs "$verb" http "$name" "${common[@]}" "--uri=$uri" \
      "--oauth-service-account-email=$backup_account"
  else
    path="$(jq -r .path "$file")"
    audience="$audience_base$(jq -r .audienceSuffix "$file")"
    run gcloud scheduler jobs "$verb" http "$name" "${common[@]}" "--uri=$api_url$path" \
      "--oidc-service-account-email=$service_account" "--oidc-token-audience=$audience"
  fi
done

if [ "$apply" -eq 0 ]; then
  echo
  echo "# Print only. Re-run with --apply to execute."
fi
