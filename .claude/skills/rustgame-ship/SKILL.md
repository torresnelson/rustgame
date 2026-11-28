---
name: rustgame-ship
description: Take a finished change in the rustgame repository from working tree to merged and deployed - branch, commit in the repo's message style, push, open a PR, wait for CI, merge with --match-head-commit, and confirm the GitHub Pages deploy. Also covers the plans/claude records. Use whenever the user says commit, push, open a PR, ship it, merge, "merge to master", deploy, or asks whether the site is updated, in rustgame.
---

# Shipping a rustgame change

The flow below is what the user has settled on. Each step exists because
skipping it went wrong before or because the user asked for it.

## 0. Before anything

- Run the checks (`rustgame-checks` skill) and have them pass. CI runs the
  same steps; a red PR wastes a round trip.
- Work on a branch, never on `master`. If you are on `master`, create one:
  `git switch -c <short-kebab-name>`.
- `.claude/` is listed in this clone's `.git/info/exclude` (to hide
  worktrees). Files under `.claude/agents/` or `.claude/skills/` need
  `git add -f <path>` the first time; after that git tracks them normally.

## 1. Commit

Message style (it is also the PR title source):

    <imperative summary, at most 50 characters>

    - <what changed, why, with `code` in backticks>
    - <one bullet per logical change>

    (this patch was generated in some part by
    [`claude-code`][claude-code-gh])
    [claude-code-gh]: https://github.com/anthropics/claude-code

    Co-Authored-By: <model name> <noreply@anthropic.com>
    Claude-Session: <session URL, if one is given in the conversation>

- No emoji and no arrow symbols anywhere (commit, PR, comments); write
  `->` in ASCII. This is a hard rule of the user's.
- Write the message to a file and use `git commit -F <file>`; heredocs and
  long inline `-m` strings get mangled or blocked by the shell guard.
- Stage specific paths, not `git add -A`; never commit `target/`, `site/`
  or secrets.

## 2. Push and open the PR

    git push -u origin <branch>
    gh pr create --base master --head <branch> --title "<summary line>" --body-file <file>

PR body: what changed and why (short bullets), what was checked (e.g.
"361 tests pass, clippy native and wasm32 clean"), then:

    Generated with [Claude Code](https://claude.com/claude-code)

    <session URL, if any>

(no emoji in that line, unlike the default attribution).

## 3. Merge, only when the user asks

"merge", "merge to master" and similar are the go-ahead; opening a PR is
not. Then:

    gh pr checks <N> --watch --interval 30
    gh pr view <N> --json headRefOid,mergeable
    gh pr merge <N> --merge --match-head-commit <full headRefOid>

- Merge commit (`--merge`), not squash or rebase: the history keeps the
  "Merge pull request #N" commits.
- `--match-head-commit` makes the merge fail if someone pushed after CI
  ran, so you never merge untested code.
- If CI fails, read the failing step's log (`gh run view <id> --log-failed`),
  fix on the branch, push, and wait again. Do not merge red.

## 4. Confirm the deploy

`pages.yml` runs after `ci.yml` passes on `master` and publishes
https://torresnelson.github.io/rustgame/. "Merged" is not "live": wait for
both runs on the merge commit before saying the site is updated.

    gh run list --workflow ci.yml --branch master --limit 1 --json headSha,status,conclusion
    gh run list --workflow pages.yml --branch master --limit 1 --json headSha,status,conclusion

Run a waiting loop in the background rather than polling by hand. If the
change is docs or `.claude/` only, the site content does not change; say so.

## 5. After merging

- Tell the user to update their checkout: `git pull` on `master` (or
  `git merge --ff-only origin/master`).
- Do not delete branches (local or remote) until the user says so; then
  check `git branch -r --merged origin/master` first and delete only merged
  ones. A branch checked out in a worktree needs that worktree removed
  first, and only if it is clean.
- Never force-push and never push to `master` directly.

## Plan records (larger tasks)

For a change that needed a plan, keep `plans/claude/<name>.md` (the plan:
request, design, constants with old/new values and why) and, when done,
`plans/claude/<name>.summary.md` in commit style: summary line, bullets in
present tense, `## Deferred` if anything was left out, `## Stats` (commits,
tests passing, checks), and the claude-code footer. Commit both with the
change.
