# Ion Rift for Neo Geo · 08

[Français](README.md) · **English** · [Guide de jeu](Jouer.md) · [Player guide](Playing.md)

**[Download Ion-Rift-08-IR68.neo](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08-IR68.neo)** · [SHA-256 checksums](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/SHA256SUMS.txt)

**Ion Rift is an unofficial Neo Geo AES and MVS conversion of [S.T.U.N. Runner](https://www.arcade-museum.com/Videogame/s-t-u-n-runner), released in arcades by Atari Games in 1989.** Rewritten in Rust with IR68, it brings wall riding, shooting and shockwaves to a new four-sector course.

Ride the tunnel walls, dodge traffic and clear a path with a shockwave. You start with twenty seconds. Each checkpoint adds eleven more.

![The four sectors of Ion Rift](docs/images/Secteurs.png)

Open the `.neo` file in a compatible emulator with your own BIOS at normal speed. Press **Start** for the checkpoint stops or **A** to drive straight through. Steer left and right, hold **A** to fire and press **B** for a shockwave. [See the controls and scoring rules](Playing.md).

## Build and tests

This build uses [IR68 `73d962b`](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo) and its Rust libraries. The compiled payload is 60 bytes smaller. The cartridge size is unchanged. For comparison, the [original 08 ROM](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08.neo) is also available.

At 12 MHz in Geolith, all 29,882 frames matched across ten runs. All 2,984 sound commands matched by frame. Raw audio differed in nine runs. The continuous test drive took 59.558 seconds on both builds. Physical hardware remains untested.

[Build instructions in French](docs/Compilation.md) · [Test report in French](docs/Tests.md) · [Raw results](validation/TNR.json) · [Rust sources](port/ionrift8)

## The original arcade cabinet

Atari Games developed and released *S.T.U.N. Runner* in 1989. [Ed Rotberg led the project and designed the game](https://www.arcadeattack.co.uk/andrew-burgess/). Andrew Burgess worked on the user interface, the tunnel construction tool and vehicle AI.

<a href="https://www.flickr.com/photos/52259888@N00/7306404130"><img src="docs/images/STUN-Runner-1989.jpg" width="360" alt="Red S.T.U.N. Runner sit-down arcade cabinet showing the seat and steering yoke"></a>

Photo [*STUN Runner 1*](https://www.flickr.com/photos/52259888@N00/7306404130) by [dan10things](https://www.flickr.com/photos/52259888@N00/), reproduced unchanged. The [CC BY-NC-SA 2.0](https://creativecommons.org/licenses/by-nc-sa/2.0/) license applies only to this photograph.

## Neo Geo conversion credits

An independent project directed by [mindofillusion](https://github.com/mindofillusion) and developed with OpenAI Codex. Ion Rift features its own course, artwork and voice cues. Unaffiliated with Atari or SNK. No BIOS included.

## License

The original Ion Rift code and documentation are available under the [MIT License](LICENSE). Third-party material retains its own terms, including the cabinet photograph by dan10things, licensed under [CC BY-NC-SA 2.0](https://creativecommons.org/licenses/by-nc-sa/2.0/).
