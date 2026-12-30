# Ion Rift for Neo Geo · 08

[Français](README.md) · **English** · [Guide de jeu](Jouer.md) · [Player guide](Playing.md)

**[Download Ion-Rift-08-IR68.neo](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08-IR68.neo)** · [SHA-256 checksums](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/SHA256SUMS.txt)

Race through four sectors on Neo Geo AES and MVS. Ride the tunnel walls, dodge traffic and clear a path with a shockwave. You start with twenty seconds. Each checkpoint adds eleven more.

![The four sectors of Ion Rift](docs/images/Secteurs.png)

Open the `.neo` file in a compatible emulator with your own BIOS at normal speed. Press **Start** for the checkpoint stops or **A** to drive straight through. Steer left and right, hold **A** to fire and press **B** for a shockwave. [See the controls and scoring rules](Playing.md).

## Build and tests

This build uses [IR68 `73d962b`](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo) and its Rust libraries. The compiled payload is 60 bytes smaller. The cartridge size is unchanged. For comparison, the [original 08 ROM](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08.neo) is also available.

At 12 MHz in Geolith, all 29,882 frames matched across ten runs. All 2,984 sound commands matched by frame. Raw audio differed in nine runs. The continuous test drive took 59.558 seconds on both builds. Physical hardware remains untested.

[Build instructions in French](docs/Compilation.md) · [Test report in French](docs/Tests.md) · [Raw results](validation/TNR.json) · [Rust sources](port/ionrift8)

## Credits

An independent project directed by [mindofillusion](https://github.com/mindofillusion) and developed with OpenAI Codex. Inspired by the tunnel racing of Atari’s *S.T.U.N. Runner*, Ion Rift features its own course, artwork and voice cues. Unaffiliated with Atari or SNK. No BIOS included.
