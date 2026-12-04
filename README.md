# NoWayOS Signing Station

**Sign only what you see.**

> Part of NoWayOS: no way to exploit what was never built in.

Every software update, firmware image and certificate is only as trustworthy
as the moment it was signed. That moment usually happens on an ordinary PC.
The key may sit safely in a token or a hardware security module, but the
person approving the signature is reading the PC's screen. Take over the PC
and it can show one release while sending another to be signed. The key is
never stolen. It is simply used.

Signing Station is a signing appliance built on
[NoWayOS](https://github.com/NoWayOS/nowayos), the Single Purpose OS. It holds
the keys, draws what it is asked to sign on its own screen, field by field and
in plain words, and signs only when a person confirms it there, at the
station. It has no network: its image contains no network driver.

Signing Station is being built here, in the open. Today its first system
boots on seL4 in QEMU: its screen, its key held in a compartment of its own,
and no network. It does not sign anything yet.

## The design

```text
 webcam ──▶ intake ──▶ parser ──▶ screen:  Release 1.4.2 · Raspberry Pi 5 · signed by: image key
                          │                   │
                   read-only copy        [ Confirm ]
                          │                   │
                          └─────▶  key  ◀─────┘
                                    │
                         signature, shown on screen
```

- **One job per compartment.** Taking the request in, parsing it, drawing it
  and holding the key happen in four separate protection domains on
  [seL4](https://sel4.systems). The parser cannot reach the key, and the key
  takes requests only from the person's confirmation.
- **What you see is what gets signed.** The parser and the key compartment
  read the same read-only copy of the request. The key compartment hashes
  those bytes itself and never signs a digest it is handed. A compromised
  intake can only send different bytes, and then the screen shows those.
- **Formats small enough to prove.** The first things it signs are NoWayOS's
  own release records: fixed-size, versioned layouts whose decoders NoWayOS
  proves with Kani and fuzzes. Anything that does not parse is shown as
  refused, and cannot be signed.
- **Nothing plugged in.** The plan: requests come in as QR codes through a
  webcam, and signatures go back out as QR codes on the screen. No USB stick,
  no cable, no network, so the air gap stays an air gap.
- **Keys sealed at rest.** On hardware with a key store, keys are bound to the
  chip. On a Raspberry Pi 5, they are sealed under a passphrase typed at the
  station.
- **Every signature accounted for.** Each one is appended to a record the
  station cannot rewrite: what was signed, with which key, and when.

Signatures are ECDSA over P-256 with SHA-256, the scheme NoWayOS devices
already check before they install an update.

## Try it

You need git, GNU Make and [Podman](https://podman.io); nothing else is
installed on your machine.

```sh
git clone https://github.com/NoWayOS/signing-station.git
cd signing-station
make setup        # once: fetches NoWayOS and Screen Compiler, builds the dev container
make qemu-test    # boots the station on seL4 in QEMU and checks what it prints and shows
make              # everything else, such as watching its screen while it runs
```

`make ci` runs every check, `make no-network` among them: it fails the build
if a network driver, device or stack is ever added.

## Who it is for

- **Anyone shipping a product on NoWayOS** who needs to sign their releases
  somewhere safer than a laptop.
- **Teams enrolling devices** who need a trustworthy place to endorse each
  unit's identity.
- **Anyone whose signing approvals happen today on a general-purpose PC.**

## What it is not

- **Not a certified HSM.** Where policy requires a hardware security module
  certified to FIPS 140-3, use one. Signing Station is designed to stand in
  front of it later, as the screen that shows what is about to be signed while
  the HSM does the signing.
- **On a Raspberry Pi 5, a demonstration.** The Pi has no secure element.
  Keys that matter belong on hardware with a key store.

## Built on NoWayOS

Already in NoWayOS:

- P-256 signature checking, and the fixed-layout release records Signing
  Station will sign;
- the UI core that draws the screen, and the display and input compartments;
- an entropy compartment to seed keys, running in QEMU.

Coming to NoWayOS for the station: signing inside a key compartment, QR codes
in and out, and storage that can only be appended to.

## First steps

1. A first system in QEMU with no network driver in it, and a build that fails
   if one is ever added. **Done.**
2. Show and confirm: release records drawn field by field, and signed only on
   confirmation.
3. Keys sealed at rest, and the record of every signature.
4. On a Raspberry Pi 5: a release signed with nothing attached but a webcam, a
   screen and a keyboard.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT licence](LICENSE-MIT), at your option. Contributions are licensed the
same way.

Security problems: please report them privately, as [SECURITY.md](SECURITY.md)
says. To contribute, see [CONTRIBUTING.md](CONTRIBUTING.md).

NoWayOS is sponsored by Adappt.ai.
