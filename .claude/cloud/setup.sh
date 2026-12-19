#!/usr/bin/env bash
# Cloud environment setup script. Run from the repository root: bash .claude/cloud/setup.sh
set -uo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
src="$root/.claude/cloud/home"
failed=()
try() { "$@" || failed+=("$*"); }

mkdir -p "$HOME/.claude"
try cp -R "$src/skills" "$src/commands" "$src/agents" "$src/CLAUDE.md" "$src/settings.json" "$HOME/.claude/"
memory="$HOME/.claude/projects/$(printf '%s' "$root" | sed 's/[^A-Za-z0-9]/-/g')/memory"
mkdir -p "$memory" && try cp "$src"/memory/*.md "$memory/"
find "$HOME/.claude/skills" \( -name '*.sh' -o -path '*/scripts/*' \) -type f -exec chmod +x {} +

try rustup component add rust-analyzer clippy rustfmt
install_mailpit() {
  local version=v1.35.1 arch tmp
  case "$(uname -m)" in x86_64) arch=amd64 ;; aarch64|arm64) arch=arm64 ;; *) echo "unsupported arch $(uname -m)"; return 1 ;; esac
  tmp=$(mktemp -d) &&
    curl -fsSL "https://github.com/axllent/mailpit/releases/download/$version/mailpit-linux-$arch.tar.gz" | tar -xz -C "$tmp" mailpit &&
    install -m 755 "$tmp/mailpit" /usr/local/bin/mailpit && rm -rf "$tmp" && mailpit version --no-release-check
}
command -v mailpit >/dev/null || try install_mailpit
for app in admin panel web; do try npm --prefix "$root/arknox-platform/apps/$app" ci; done

try service postgresql start
config="$root/arknox-platform/apps/api/config"
for env in development test; do
  url=$(grep -oE 'postgres://[^"]+' "$config/$env.yaml" | head -1)
  [[ $url =~ postgres://([^:]+):([^@]+)@[^/]+/([A-Za-z0-9_]+) ]] || { failed+=("database url in $env.yaml"); continue; }
  user=${BASH_REMATCH[1]} pass=${BASH_REMATCH[2]} db=${BASH_REMATCH[3]}
  su postgres -c "psql -tAc \"select 1 from pg_roles where rolname='$user'\"" | grep -q 1 ||
    try su postgres -c "psql -c \"create role \\\"$user\\\" login superuser password '$pass'\""
  su postgres -c "psql -tAc \"select 1 from pg_database where datname='$db'\"" | grep -q 1 ||
    try su postgres -c "createdb -O '$user' '$db'"
done

mcp() { claude mcp get "$1" >/dev/null 2>&1 || try claude mcp add --scope user "$@"; }
mcp Neon --transport http https://mcp.neon.tech/mcp
try npx -y playwright install --with-deps chromium
mcp chrome-devtools -- npx -y chrome-devtools-mcp@latest --headless --isolated
command -v uvx >/dev/null || try pip install uv
mcp aws-mcp -- uvx mcp-proxy-for-aws@latest https://aws-mcp.us-east-1.api.aws/mcp
[ -n "${GSC_CREDENTIALS_JSON:-}" ] && printf '%s' "$GSC_CREDENTIALS_JSON" > "$HOME/.gsc.json" &&
  mcp gsc -e GSC_AUTH_MODE="${GSC_AUTH_MODE:-oauth}" -e GSC_OAUTH_SECRETS_FILE="$HOME/.gsc.json" -e GSC_SITE_URL="${GSC_SITE_URL:-}" -- npx -y suganthan-gsc-mcp

(( ${#failed[@]} )) && printf 'FAILED: %s\n' "${failed[@]}"
echo "setup finished with ${#failed[@]} failure(s)"
