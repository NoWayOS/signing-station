# Contributing to Signing Station

Thank you for helping. Signing Station is an offline signing appliance on
NoWayOS. Every change to it is judged by the same gates as NoWayOS's, written
down in [Defence Agent](https://github.com/NoWayOS/defence-agent); read its
`GATES.md` before your first pull request. This page is the short version.

## Before you start

- **Start from an issue** a maintainer has accepted (gate T1). Open one, or
  say on an existing one that you would like to take it.
- **A security problem is never an issue:** report it privately, as
  [SECURITY.md](SECURITY.md) says.
- Read the [README](README.md): what the station is, its design, and how to
  run it.

## Build and check

Everything runs in NoWayOS's dev container. `make setup` fetches NoWayOS and
Screen Compiler into this folder, at the commits `nowayos.rev` and
`screen-compiler.rev` name, and builds the container. Then:

```sh
make dev            # the screens in a browser window, while you work
make check          # lint, tests, screens and the system booted in QEMU
make ci             # before you open a pull request
```

`make ci` is the gates' build stage: a pull request must pass it.

## What a change keeps

- **No network, ever.** No protection domain with the network role, no network
  device, no network stack or driver. `make no-network` fails the build if one
  is added; a new device of any kind is added to that check's list, with its
  reason.
- **A private key stays in the key protection domain.** No other protection
  domain maps the keys' memory, and the key PD signs only bytes it has read
  and hashed itself, never a digest it is handed.
- **What is shown is what is signed.** Nothing may sit between the bytes the
  screen describes and the bytes that are signed.
- **Everything brought to the station is hostile until checked.** Inputs are
  bounded before they are read, parsers return typed errors and never panic,
  and every parser has property tests and a fuzz target.
- **Every grant is listed.** A change to `app/systems/*.system` changes the
  `.grants` file beside it in the same commit; widening a grant is a security
  change, so say so in the pull request.
- `unsafe` is forbidden; `unwrap`, `expect`, `panic!`, unchecked indexing and
  unchecked arithmetic are refused outside tests (the NoWayOS baseline, which
  `make deny` checks).
- Dependencies are MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause or ISC. Anything
  else needs a maintainer's written agreement first: ask in the issue.
- No secrets, keys or credentials anywhere, not even for tests: test keys are
  made for the run and never stored (`make secrets`).

## Pull requests

- Keep each one small and about one thing, with its tests.
- **Every commit carries a `Signed-off-by` line** (`git commit -s`): with it
  you certify the [Developer Certificate of Origin 1.1](https://developercertificate.org/),
  that you wrote the change or have the right to submit it under the
  project's licence. Gate P1 fails a commit without one.
- Say in the pull request how the change was tested, and whether an AI
  assistant wrote any of it.
- Your contribution is licensed as the project is, MIT OR Apache-2.0
  ([README](README.md#licence)).

## AI assistants

You may use one. Say so in the pull request, and which parts it wrote: you
answer for every line as if you had written it.

## For maintainers

Until outside contributors join, the maintainers' own commits need no
`Signed-off-by` line; every contributor's commit does. An assistant never
signs off on anyone's behalf.
