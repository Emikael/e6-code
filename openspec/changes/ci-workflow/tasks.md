# Tasks

One local commit per task that changes a file. Nothing is pushed before 3.1.

## 1. Workflow and rule

- [x] 1.1 (`release`) Write `.github/workflows/check.yml` as in design sections 1 and 2. Done when its steps, run in order in a fresh clone with an isolated home and none of the user's tools on the path, exit with zero and leave `git status` clean.
- [x] 1.2 (`qa`) Break the preparation in that clone, one thing at a time: another valid SHA-256 for each of the three archives, a download address that does not answer, and the `just` and nextest minimums raised above the pinned versions. Done when each run exits with non-zero, a wrong SHA-256 leaves nothing unpacked from that archive, and a raised minimum is named in the output.
- [x] 1.3 (`release`) Run actionlint 1.7.12 and zizmor 1.33.1 from a temporary folder, after verifying the checksum of each download. Done when both report nothing on the workflow and neither is installed.
- [x] 1.4 (`release`) Add the rule of design section 3 to `main.json` and its read-back to `setup-github.sh`. Done when `bash scripts/setup-github.sh --check`, with the rule not applied yet, exits with non-zero and reports as WRONG only "main rules" and the new line about the check.

## 2. Docs

- [x] 2.1 (`docs-i18n`) `AGENTS.md`: `main` takes only a PR whose `just check` passed on GitHub on top of the current `main`, and `.github/` enters the map. `release.md`: downloaded tools are pinned by version and SHA-256. Done when the diff shows only those lines.
- [x] 2.2 (`docs-i18n`) `docs/03`: `.github/` in the tree. `docs/05`, "Gates de qualidade no CI": the gates that exist run in one required check, `just check`, and each story adds its own. `docs/backlog.md`: under M12, the line `M12-2 Contribuições de fora`, result "O `CLA.md` está publicado e um check obrigatório só passa com o acordo aceito; só então o repositório recebe PR de quem não é colaborador", depends on M0-2. Done when the diff shows only those lines and `just check` passes.

## 3. Proof on GitHub (approved as a whole by ASSUMPTION 4)

- [x] 3.1 (main thread) Push the branch and open the PR. Done when `just check` is green on GitHub and the PR has the link and the time of the run.
- [x] 3.2 **The maintainer** runs `bash scripts/setup-github.sh` from this branch. Done when every line of the final check says `ok`, with `just check`, 15368 and the up-to-date setting read back.
- [x] 3.3 (main thread) Push a commit with one badly formatted file. Done when the run is red, the log names the file, and `gh pr view --json mergeStateStatus` says `BLOCKED`.
- [ ] 3.4 (main thread) Push the revert of 3.3. Done when `mergeStateStatus` says `BLOCKED` while the run is going, and `CLEAN` once it is green.

## 4. Validation (`AGENTS.md`, "Validation of every story")

Step 1 is the design, step 4 is section 3, and step 7 does not apply. 4.1 and 4.2 come before 3.1.

- [x] 4.1 (`release`, steps 3 and 5) Remove what no requirement needs. Done when `just check` passes and every line of the workflow has a use the design names.
- [x] 4.2 (`security`, step 6) Try to break it: token reach, script injection from PR fields, downloads, the rule. Done when there is no open finding, or each one is fixed and proved again.
- [ ] 4.3 `openspec validate ci-workflow --strict` passes, and the PR says which task proved each scenario and which ones were only read back.
- [ ] 4.4 (`reviewer`, step 8) Score the diff with the evidence of section 3. Done with 11 of 14 or more and no zero.

After the merge: archive the change and mark M0-2 done with the PR number in `docs/backlog.md`.
