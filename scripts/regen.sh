#!/usr/bin/env bash
# Regenerate Rust bindings from a running Nautobot instance.
#
# Combines fetch_schema.sh and generate.sh into a single workflow
# with idempotency verification.
#
# Usage:
#   ./scripts/regen.sh [NAUTOBOT_URL]
#
# Environment variables:
#   NAUTOBOT_URL: URL of the Nautobot instance (default: http://localhost:8080)
#   NAUTOBOT_TOKEN: Optional API token for authenticated access
#   OPENAPI_GENERATOR_VERSION: Generator version (default: v6.6.0)
#   SKIP_IDEMPOTENCY: Set to 1 to skip idempotency check

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

cd "${REPO_ROOT}"

NAUTOBOT_URL="${1:-${NAUTOBOT_URL:-http://localhost:8080}}"

echo "=== Nautobot OpenAPI Regeneration ==="
echo "Target: ${NAUTOBOT_URL}"
echo ""

echo "Step 1/4: Fetching OpenAPI schema..."
"${SCRIPT_DIR}/fetch_schema.sh" "${NAUTOBOT_URL}"
echo ""

echo "Step 2/4: Generating Rust bindings..."
"${SCRIPT_DIR}/generate.sh"
echo ""

echo "Step 3/4: Verifying build..."
cargo check --workspace
echo ""

if [[ "${SKIP_IDEMPOTENCY:-}" == "1" ]]; then
    echo "Step 4/4: Skipping idempotency check (SKIP_IDEMPOTENCY=1)"
else
    echo "Step 4/4: Verifying idempotency..."

    TEMP_DIR=$(mktemp -d)
    cp -r crates/nautobot-openapi/src "${TEMP_DIR}/src_before"

    "${SCRIPT_DIR}/generate.sh" > /dev/null 2>&1

    if diff -rq "${TEMP_DIR}/src_before" crates/nautobot-openapi/src > /dev/null 2>&1; then
        echo "  Idempotency check passed: regeneration produces identical output"
    else
        echo "  WARNING: Idempotency check failed - regeneration produced different output"
        echo "  This may indicate non-deterministic generation or schema changes"
        diff -rq "${TEMP_DIR}/src_before" crates/nautobot-openapi/src || true
    fi

    rm -rf "${TEMP_DIR}"
fi

echo ""
echo "=== Regeneration complete ==="
echo ""
echo "Next steps:"
echo "  1. Review changes: git diff crates/nautobot-openapi"
echo "  2. Run tests: cargo test --workspace"
echo "  3. Update CHANGELOG.md if schema version changed"
