#!/bin/bash
set +x
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
[[ -t 0 ]] || { echo "Run this in Terminal." >&2; exit 1; }
repo=astings/homefolio
environment=macos-signing
endpoint="repos/$repo/environments/$environment"
export GH_HOST=github.com
unset GH_DEBUG
GH_TOKEN=$(gh auth token --hostname github.com --user astings)
export GH_TOKEN

echo "Checking $repo and its main-only $environment environment..."
if [[ $(gh api user --jq .login) != astings ||
      $(gh api "repos/$repo" --jq .id) != 1512397066 ||
      $(gh api "repos/$repo/collaborators?per_page=100" --paginate --jq '.[] | select(.permissions.push) | .login') != astings ||
      $(gh api "$endpoint" --jq .deployment_branch_policy.custom_branch_policies) != true ||
      $(gh api "$endpoint/deployment-branch-policies" --jq '.total_count == 1 and .branch_policies[0].name == "main" and .branch_policies[0].type == "branch"') != true ]]; then
    echo "Check the GitHub account, repository writers and main-only branch rule." >&2
    exit 1
fi

shopt -s nullglob
files=(*.p12)
if [[ ${#files[@]} != 1 || ! -f ${files[0]} || -L ${files[0]} ]]; then
    echo "Expected one Developer ID Application .p12 in the project root." >&2
    exit 1
fi
cert=${files[0]}
git check-ignore -q -- "$cert" || { echo "Certificate must be ignored by Git." >&2; exit 1; }
echo "All inputs are hidden. Use your Apple app-specific password here."
IFS= read -rs -p "Password for the .p12 export: " password
echo
[[ -n $password ]] || exit 1
subject=$(printf '%s\n' "$password" |
    /usr/bin/openssl pkcs12 -in "$cert" -clcerts -nokeys -passin stdin |
    /usr/bin/openssl x509 -noout -subject -nameopt RFC2253)
if [[ $subject != *'CN=Developer ID Application: '* || ! $subject =~ ,OU=([A-Z0-9]{10}), ]]; then
    echo "Expected a Developer ID Application certificate." >&2
    exit 1
fi
team=${BASH_REMATCH[1]}
IFS= read -rs -p "Apple Account email: " account
echo
IFS= read -rs -p "App-specific password for notarization: " app_password
echo
[[ $account == ?*@?* && -n $app_password ]] || { echo "Missing email or password." >&2; exit 1; }
read -r -p "Set the five Apple secrets in $repo / $environment? [y/N] " answer
[[ $answer == [yY] ]] || { echo "Cancelled. No secrets sent."; exit 0; }

set_secret() {
    gh secret set "$1" --repo "$repo" --env "$environment"
}
printf '%s' "$team" | set_secret APPLE_TEAM_ID
printf '%s' "$account" | set_secret APPLE_ID
printf '%s' "$app_password" | set_secret APPLE_PASSWORD
printf '%s' "$password" | set_secret APPLE_CERTIFICATE_PASSWORD
base64 -i "$cert" | set_secret APPLE_CERTIFICATE
echo "Five environment secrets saved. You can close this window."
