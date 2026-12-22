# pstack model configuration for this repository. One line per role, format `<model> <effort>`.
# `opus` is Opus 5.6 and `sonnet` is Sonnet 5.6 in Claude Code v2.1.354 or later.
# If a file with the same roles exists in ~/.claude/rules/, the lines here win for this repository.
# defaults: 3
# budget: medium (high)
feature, refactoring: opus high
bug-fix: opus high
perf-issue: opus high
hillclimb: opus high
judgment and prose: opus high
arena runners: opus high, sonnet high
arena cross-judge pool: opus high
swarm workers: sonnet high
interrogate reviewers: opus xhigh, sonnet high
