# R1 brief — @software-engineer — WEB-T2: GitHub Pages workflow + FUNDING.yml for the Fettle homepage

Repo `/home/sheppe/projects/fettle`, branch `main`, HEAD `e74d2ea` (+ docs commit). Read: `docs/website/PLAN.md` (D-WEB-1, D-WEB-3, D-WEB-6), `.github/workflows/ci.yml` (style), and the owner's reference `~/projects/K2-Camera-Widget/.github/workflows/pages.yml` + `.github/FUNDING.yml`. Context: repo `sheppe/Fettle` currently has **no Pages site** (`has_pages:false`) — the workflow must be able to turn Pages on itself without a repo-admin token; GitHub's `actions/configure-pages` supports `enablement: true` (uses the workflow token with `pages: write` to create the Pages site with build type `workflow`). Verify that input exists for the version you pin (docs/action.yml) and use it.

## Deliverable
1. **`.github/workflows/pages.yml`**:
   - name `Pages`; triggers: `push` to `main` with `paths: ['site/**', '.github/workflows/pages.yml']`, `workflow_dispatch`;
   - `permissions: {contents: read, pages: write, id-token: write}`; `concurrency: {group: pages, cancel-in-progress: true}`;
   - one job `deploy` on `ubuntu-latest`, `environment: {name: github-pages, url: ${{ steps.deployment.outputs.page_url }}}`;
   - steps: `actions/checkout@v7`; `actions/configure-pages@v6` **with `with: enablement: true`**; `actions/upload-pages-artifact@v5` with `path: site`; `id: deployment` `actions/deploy-pages@v5` (match K2 versions/style; add a short header comment).
   - sanity: YAML parses; no syntax slips; the `site` path exists once UX commits it (if site/ absent when you commit, that's fine — the workflow only runs on push after both are in).
2. **`.github/FUNDING.yml`**: `# Shows a Sponsor button on the repository linking to Ko-fi.` + `ko_fi: sheppe` (same as K2).
3. Validate locally: YAML loader (`python3 -c "import yaml..."` or ruby/other available tool) + a printed structure check; run `python3 scripts/check-license-headers.py` and `check_docs.py` to confirm no new lint hits from your files (if the license checker covers yml and demands SPDX, follow the repo convention rather than fighting it).
4. Consider whether `.github/workflows/pages.yml` needs anything else for a project page served under `/Fettle/` — the site uses relative paths (`assets/...`) so no base-path config is needed; say so in the report. Do NOT add a custom domain/CNAME. Do NOT touch `site/**`, README, CHANGELOG, docs/phase*, or app code.
5. Commit explicit paths (`ci(site): GitHub Pages workflow for site/ + FUNDING.yml (WEB-T2)`), **no push**; siblings (UX site, writer docs) interleave — stack. Report `STATUS / SUMMARY / FILES / VALIDATION / PAGES-ENABLE NOTE / NEXT`.

## Note on CI
The public CI has pre-existing windows-latest failures (`export_destination_tests`, since fix10) and one bench failure at `400fca3` — out of scope here (D-WEB-6); do not touch CI/tests for it. After the push the Pages run is the one to watch.
