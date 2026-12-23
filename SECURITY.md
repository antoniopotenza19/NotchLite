# Security

NotchLite is an experimental preview. The documented review covers the sources and synthetic regression cases; it does not certify the product.

If you find a security problem, use GitHub's private reporting if it is available for the repository. Do not publish credentials, personal data or sensitive operational details in issues. The existing reports do not demonstrate remote code execution.

## Current boundaries

Links created by dragging accept only HTTP/HTTPS. Opening files chosen by the user goes through Windows file associations. Turning off weather stops the worker's wait and prevents further refreshes; a request already started may still complete.

Limits on HTTP responses and images, timeouts, native codecs and long-term use still need work. No exploit tests, or tests against live endpoints, have been run. The surfaces covered fully or in part are in the ledger docs/review/security/coverage.json.
