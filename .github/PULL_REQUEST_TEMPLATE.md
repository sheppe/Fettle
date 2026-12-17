## Summary

<!-- What does this PR change, and why? Link the issue if there is one. -->

## Type of change

- [ ] Bug fix
- [ ] Feature
- [ ] Documentation / packaging / CI
- [ ] Refactor or performance (no behaviour change)

## How was it tested?

<!-- Commands run and results. e.g. `make check`, `make bench-check`, `make ui-workflow`, fuzz target / campaign. -->

- [ ] `make check` (fmt, clippy `-D warnings`, layers, license, tests) passes
- [ ] Relevant widget/UI harness cases pass (if UI changed)
- [ ] Benchmark regression gate passes (if repair/IO/ops changed)
- [ ] User guide / changelog updated (if user-visible)

## Checklist

- [ ] Commits are focused and conventional-commit styled
- [ ] New `.rs` files start with `// SPDX-License-Identifier: MIT`
- [ ] No build artifacts, downloaded binaries, fuzz corpus, or user models are committed
- [ ] Core crates remain UI-agnostic (`cargo xtask layers`)
- [ ] I agree my contribution is licensed under the repository's MIT license and follows the Code of Conduct
