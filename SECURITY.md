# Security policy

Signing Station is an offline signing appliance on NoWayOS: it holds signing
keys, shows what it is asked to sign, and signs only on a person's
confirmation there. If you find a security flaw in it, please tell us
privately, so that we can fix it before anyone else can use it.

Signing Station is at an early stage: it does not sign anything yet, and
nothing here should hold a key that matters.

## Reporting a vulnerability

**Please do not open a public issue, pull request or discussion.** Report it
privately, either:

- through GitHub's private vulnerability reporting: **Report a vulnerability**
  on this repository's **Security** tab; or
- by email to **security@nowayos.com**.

Please tell us what is affected (crate, protection domain, system, commit),
how to reproduce it — ideally with the smallest record or input that shows
it — and what an attacker could do with it. Use synthetic records and
throwaway keys only: never send a real release's records or any private key.

## Scope

In scope: the code in this repository — the station's application, its
protection domains' programs, its system description and its build tooling —
on `main` and in each supported release. That includes a flaw that lets the
station sign something other than what its screen showed, sign without a
person's confirmation at the station, give up a private key, or reach a
network.

Out of scope:

- **NoWayOS itself**: the key, entropy, display and input protection domains
  the station runs, the UI runtime and the record formats are NoWayOS's, which
  has [its own security policy](https://github.com/NoWayOS/nowayos/blob/main/SECURITY.md):
  report a flaw in them there.
- **Physical attacks on a Raspberry Pi 5.** The Pi has no secure element: on
  it the station is a demonstration, and someone holding the board can read
  its memory.
- **Third-party code**, including our Rust dependencies. Please report those
  to their maintainers — and tell us too, if the station's use of them is
  affected.

## What we aim to do

- To acknowledge your report within **5 working days**.
- To give you our assessment — whether we consider it a vulnerability, and how
  severe — within **15 working days**.
- To keep you informed at least every **30 days** until it is resolved.
- To agree a disclosure date with you: by default when the fix is released, and
  **no later than 90 days** after your report unless we both agree otherwise.
- To credit you in the advisory, by the name you choose, unless you would
  rather not be credited.

## Supported versions

Until the first release, only `main` is supported. Once releases begin, each
release states how long it receives security fixes.

## How fixes are announced

Each fixed vulnerability gets a security advisory where this repository is
hosted, and a line in the release notes' security changes. An advisory says
what is affected, how severe it is, the fixed version, any workaround, and who
reported it.
