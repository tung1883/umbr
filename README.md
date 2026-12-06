<h1>
<p align="center">
  <img src="assets/logo.svg" alt="Umbr logo" width="128">
  <br>Umbr
</h1>
  <p align="center">
    Run several AI coding agents side by side, each on its own account.
    <br />
    A terminal app and a desktop app for Claude Code, Codex and Pi.
    <br />
    <a href="#about">About</a>
    ·
    <a href="#download">Download</a>
    ·
    <a href="docs/usage.md">Documentation</a>
    ·
    <a href="CONTRIBUTING.md">Contributing</a>
    ·
    <a href="HACKING.md">Developing</a>
  </p>
</p>

![Umbr desktop app: accounts in the sidebar and an empty workspace](assets/desktop.png)

## About

Coding agents are good at working. Looking after several of them is the tedious
part: logging out of one account to use another, losing a session when a limit
is reached, and forgetting which terminal was doing what. Umbr keeps each
account in its own folder, opens agents in panes, hands a session over to
another account, and restores your panes after a restart.

It also reads the repository you work in. It draws a map of its modules, keeps
architecture pages up to date, flags a rule when the code behind it changes,
and checks process models with Quint. None of this uses AI.

**`umbr-repomap`** is the mapping part as a Rust library of its own:
[`rust/crates/umbr-repomap`](rust/crates/umbr-repomap).

Umbr runs no API proxy, sends no telemetry and never changes your credential files.
The name is the umbra, the darkest part of the moon's shadow.

## Download

Windows: download the installer from the [latest release](https://github.com/tung1883/umbr/releases/latest). It is a beta and not signed, so Windows shows a warning; the release notes explain how to continue.

Or build it with Rust:

```powershell
git clone https://github.com/tung1883/umbr
cd umbr
cargo install --path rust --bin umbr --bin ub
umbr add personal
umbr
```

Umbr is developed on Windows. For the desktop app, see
[gui/README.md](gui/README.md).

## Documentation

- [Using umbr](docs/usage.md): accounts, panes, handoff, maps, rules and models.
- [Desktop app](gui/README.md): install, build, and what each agent supports.

## Contributing and Developing

Ideas and bug reports are welcome. Read
[Contributing to umbr](CONTRIBUTING.md) before you open a pull request, and
[Developing umbr](HACKING.md) to build and test it.

## Roadmap and Status

Umbr is in daily use by its author and still changes quickly. Items marked exploratory may be dropped.

The plan, roughly in order:

|  #  | Step | Status |
| :-: | --- | :----: |
| 1 | Isolated accounts for Claude Code, Codex and Pi | ✅ |
| 2 | Several agents side by side in panes | ✅ |
| 3 | Desktop app next to the terminal app | ✅ |
| 4 | Handing a session to another account, by hand or at the limit | ✅ |
| 5 | Editing a transcript block by block | ✅ |
| 6 | Copying plugins, skills and MCP servers between profiles | ✅ |
| 7 | Maps and architecture pages | ✅ |
| 8 | Rules linked to code and tests | ✅ |
| 9 | Process diagrams and Quint models | ✅ |
| 10 | Choose when a handoff happens | ❌ |
| 11 | Facts that survive compaction | ❌ |
| 12 | A checked pickup | ❌ |
| 13 | Smaller tool output | ❌ |
| 14 | Originals on demand | ❌ |
| 15 | Shorter answers | ❌ |
| 16 | Usage and cost over time | ⚠️ |
| 17 | Memory shared between agents | ❌ |
| 18 | Learning from sessions that went wrong | ❌ |
| 19 | Only the skills a task needs | ❌ |
| 20 | A glossary | ❌ |
| 21 | Decision records | ❌ |
| 22 | A start in an existing codebase | ❌ |
| 23 | A sandbox for each pane | ❌ |
| 24 | A check of the agent setup | ❌ |
| 25 | Check results that return to the agent | ❌ |
| 26 | A way to tell whether a setup change helped | ❌ |
| 27 | Project terms as a small ontology | ❌ |
| 28 | Proof tools beyond Quint | ❌ |

### Long sessions

#### Choose when a handoff happens

Today the automatic handoff waits until usage reaches 95%. Let each account set its own threshold, so that a session can move while there is still room to finish a step.

#### Facts that survive compaction

Each compaction summarises the summary before it, and decisions wear away. Write what was verified, ruled out, decided or changed to a file at the moment it happens. [hbinhng/handoff](https://github.com/hbinhng/handoff) does this with a ledger.

#### A checked pickup

When a session resumes elsewhere, first confirm the branch, run a quick check command and have the agent state where things stand, before it may change anything.

### Context and cost

#### Smaller tool output

Logs, JSON and search results fill most of a long context. Shrink them before the model reads them. [headroom](https://github.com/headroomlabs-ai/headroom) is one project to build on, as a library or MCP server.

#### Originals on demand

Whatever is shortened stays on disk, and the agent can ask for the full text. Shortening must never lose information for good.

#### Shorter answers

Measure how much of the output repeats what is already known, and let a profile ask for terse replies.

#### Usage and cost over time

The dashboard and statusline show current figures. Add history for each account and project, so that a change to the setup can be judged by numbers.

### Knowledge

#### Memory shared between agents

Profiles keep memory apart on purpose. Offer a store that chosen profiles and agents share, with duplicates removed and each entry traceable to the session it came from.

#### Learning from sessions that went wrong

Find repeated corrections and failed attempts in past transcripts and propose a line for the project's instructions. A person accepts or rejects each one. Both [ECC](https://github.com/affaan-m/ECC) and [headroom](https://github.com/headroomlabs-ai/headroom) have versions of this.

#### Only the skills a task needs

Hundreds of installed skills cost context before the work starts. Show what each one costs, find the ones never used, and load sets for each project.

#### A glossary

One page of the project's words and what they mean, kept next to the architecture pages and given to the agent, so that people and agents use the same names.

#### Decision records

Short Architecture Decision Records: what was decided, why, and what it replaced. Linked to code like rules, and flagged when that code changes.

### Existing code

#### A start in an existing codebase

A guided first day in a repository umbr has never seen: map it, draft the architecture pages, collect the words for the glossary, record the first rules from what the tests already promise, and mark what nobody understands yet.

### Safety

#### A sandbox for each pane

Limit which folders an agent can write and which hosts it can reach, chosen when the pane opens. Sandbox runtimes such as `srt` are the thing to study, with Windows as the hard part.

#### A check of the agent setup

Scan hooks, MCP servers, permissions and agent files of every profile for secrets and risky settings. [ECC](https://github.com/affaan-m/ECC) ships a scanner of this kind.

### Verification

#### Check results that return to the agent

When a rule's test or a model check fails, hand the agent the failure and let it try again, within a limit a person sets.

#### A way to tell whether a setup change helped

Run the same tasks before and after a change to instructions, skills or tools, and compare success, time and tokens.

#### Project terms as a small ontology

Exploratory: give the glossary types and relations, so that rules can reject changes that mix up concepts.

#### Proof tools beyond Quint

Exploratory: for the few places where a model check is not enough, try a verification platform such as [Strata](https://github.com/strata-org/Strata).

## Your accounts

Umbr moves transcripts between profiles that you own. It does not bypass usage
limits. Use it only with accounts that are yours, within the terms of the
services behind them.

## Related projects

Other projects by the same author:

- [Totality](https://github.com/tung1883/totality): A fast file manager for Windows: PC drives, Mac disks, clouds, free encrypted storage.
- [Plain](https://github.com/tung1883/plain): A minimal Android phone that still gets work done.
- [Lüdd](https://github.com/tung1883/luedd): A download manager with a desktop app, CLI and browser extension.

## License

[MIT](LICENSE)
