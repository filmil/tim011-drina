[![Test](https://github.com/filmil/tim011-drina/actions/workflows/test.yml/badge.svg)](https://github.com/filmil/tim011-drina/actions/workflows/test.yml)
[![Tag and Release](https://github.com/filmil/tim011-drina/actions/workflows/tag-and-release.yml/badge.svg)](https://github.com/filmil/tim011-drina/actions/workflows/tag-and-release.yml)

# Марш на Дрину

"Марш на Дрину" (March on the Drina) is a turn-based strategy game for the
TIM-011, a CP/M computer that the Mihajlo Pupin Institute in Belgrade made for
schools from 1987.
It is loosely based on the Battle of Cer in August 1914, the first victory of
the Allies in the First World War.

The game is being written.
Step 2 of [the plan](docs/design.md#steps) is on its way: two players take
turns, and their units march, dig in and rest.
Sight and battles come next.

![The title](docs/mockups/1-title.png)
![The map](docs/mockups/2-map.png)
![A battle](docs/mockups/3-battle.png)
![The telegram at the end of the day](docs/mockups/4-telegram.png)

These pictures are mockups, at the resolution of the computer.
The places of the units, the numbers and the telegram are examples.

## The game

You lead the Serbian or the Austro-Hungarian side through ten days, with three
turns each, against the computer or a second player.
Take the heights of Cer and Iverak, hold the towns, and keep your soldiers
rested and supplied.

[docs/design.md](docs/design.md) has the rules and the plan, and
[docs/history.md](docs/history.md) says what happened.

## Playing

The releases have `drina.img`, a diskette that starts the game when the
TIM-011 is switched on.
The arrow keys or the keypad move the cursor.
`M` marches, `U` digs in, `O` rests, the space bar goes to the next unit, and
`K` ends the turn.
`?` shows the keys, and [docs/design.md](docs/design.md#orders) has the rules.

## Building

```
bazel build //...
bazel test //...
```

The build is hermetic.
Bazel fetches every tool: SDCC for the game, Rust for the tools and tests, and
a C toolchain that builds the rules of the game for the tests.
The host needs only Bazel.

* `bazel build //disk:drina_img` makes `drina.img`.
* `bazel build //gen:preview` draws the first screen, for looking at it.
* The tests switch on a simulated TIM-011 from
  [tim011-rom](https://github.com/filmil/tim011-rom), with its new boot and
  keyboard ROMs, and play the game from the diskette.
  They keep pictures of the screen among their outputs.

| Directory | Contents |
|-----------|----------|
| `data` | The map, the units and the font, as text. |
| `gen` | Turns the data into C, and draws the map. It also checks the map. |
| `game` | The game: rules and screens in C, drawing and keyboard in assembly. |
| `boot` | The boot sector, which loads the game. |
| `disk` | The diskette, and the tests that play it. |
| `tools` | Small build tools. |
| `build` | The Bazel rule that builds a program with SDCC. |

## License

Apache License 2.0, see [LICENSE](LICENSE).
