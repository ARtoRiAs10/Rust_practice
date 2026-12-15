# Security & OWASP checklist

Report vulnerabilities via GitHub Security Advisories. This is a local text-processing CLI: it reads a file/stdin you point it at and prints statistics. It makes no network calls and holds no secrets.

| OWASP 2021 | Assessment |
|---|---|
| A01 Broken access control | N/A — no auth, no server. File access is limited to paths the invoking user already chose. |
| A03 Injection | No shell/SQL/eval. JSON output escapes `\\` and `"` in words. Input is treated as bytes→String; invalid UTF-8 files error cleanly (`read_to_string` → exit 2). |
| A04 Insecure design / DoS | Unbounded stdin/file size is read into memory — inherent to the tool's purpose; mitigations: document trusted-input use, OS-level limits. No recursion/stack risk (iterative tokeniser). |
| A05 Misconfiguration | No config files, no env secrets. CI uses least-privilege `permissions: contents: read`. |
| A06 Vulnerable components | **Zero runtime dependencies** (std only) — minimal supply-chain surface. `cargo audit` job in CI + Dependabot cargo weekly. |
| A08 Integrity | Release profile uses LTO; lockfile committed for reproducible builds. No code downloading/execution. |
| A09 Logging/errors | Errors go to stderr with exit code 2; no panics on bad input paths (tested CLI path). |
| A10 SSRF | N/A — no network calls at all. |
