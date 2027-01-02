# Design

"Марш на Дрину" is a turn-based strategy game for one or two players.
It is loosely based on the Battle of Cer, from 15 to 24 August 1914.
This document says what the game is.
It is the reference for the code and the tests, and a change of the rules
changes it too.

The pictures in `mockups` show the look.
The places of the units, the numbers and the telegrams in them are examples.

## Goals

* The whole battle fits in one evening: 30 turns, each a few minutes long.
* Every rule can be explained on one screen.
* The player sees the reasons for a result before giving an order.
* Nothing is taken from another game: the map, the rules, the pictures, the
  text and the arrangement of the music are made for this one.

## Screens

| Screen | Mockup | What it is for |
|--------|--------|----------------|
| Title | [1-title](mockups/1-title.png) | New game, play the march, load a game, language |
| Map | [2-map](mockups/2-map.png) | Orders |
| Battle | [3-battle](mockups/3-battle.png) | One attack, in up to three rounds |
| Telegram | [4-telegram](mockups/4-telegram.png) | The end of each day |

The screen has 512 by 256 pixels with four levels, and a pixel is one and a
half times as high as it is wide.
Everything has to be readable on a green, an amber and a black and white
monitor, so no meaning depends on a color.
Serbian units are bright with dark figures.
Austro-Hungarian units are dark with a bright frame.

## The map

* 17 rows of hexes, each 24 pixels wide, with rows 14 pixels apart.
  Even rows have 16 hexes, and odd rows have 15 and begin 12 pixels further
  right.
  One hex is about four kilometers wide.
* It shows the land between the Drina, the Sava, Šabac and Krupanj.
* Terrain: plain, forest, hill, mountain and town.
* Rivers are between hexes, and roads go from center to center.
  `data/map.txt` has the map, the places and the units, and says how to read
  it.
* One unit stands on one hex.

| Terrain | Cost to enter | Defense |
|---------|---------------|---------|
| Plain | 2 | 0 |
| Town | 2 | +2 |
| Forest | 3 | +1 |
| Hill | 3 | +1 |
| Mountain | 4 | +2 |
| Along a road | 1 | as the terrain |
| Across a small river | 2 more | +1 |
| Across the Drina or the Sava | all points, only at a crossing | +2 |

A road has a bridge over a small river, so the step still costs 1.
The step over the Drina or the Sava has to be the first and only one of a
march.

## Time

The game has ten days with three turns each: morning, afternoon and night.
In a turn the Serbian side gives orders to all its units, and then the
Austro-Hungarian one.
Reinforcements come when their side begins its part of the turn, and take
the place on their hex, as a march does.
When another unit is on their hex, they come to a hex next to it, and when
there is no room, they wait for the next turn.
At night units see and shoot only the next hex, guns do not fire over a
distance, and a charge is stronger.

Rain is set at the start of each day.
It doubles the cost of plains and mountains, except along a road.

## Units

There are about a dozen units on each side, most of them divisions or parts
of divisions.
`history.md` says which.

| Value | Range | Meaning |
|-------|-------|---------|
| Strength | 0 to 99 | Hundreds of men |
| Guns | 0 to 99 | Guns |
| Morale | 0 to 10 | At 2 or less the unit does not attack, and at 0 it runs |
| Rest | 0 to 10 | Falls with marches and fights |
| Ammunition | 0 to 10 | Falls with fire |

Infantry has 8 movement points, cavalry 12 and artillery 6.
A unit with rest 3 or less has half of them.

## The cursor

A frame in the shape of a hex marks the hex that the side panel describes.
The keys of the keypad move it, and so do the letters around S, for a
keyboard without a keypad.

| Keypad | Letter | Direction |
|--------|--------|-----------|
| 7 | Q | up and left |
| 9 | E | up and right |
| 4 | A | left |
| 6 | D | right |
| 1 | Z | down and left |
| 3 | C | down and right |
| 8 | W | two rows up |
| 2 | X | two rows down |

The arrow keys move it too, by one hex.
Up and down go one row and stay in the same column of the map data, so the
frame sways half a hex from row to row.
The arrows alone reach every hex.

The frame does not leave the hexes of the game.

The line at the bottom names these keys.
At the start the side panel shows them too, with the help key and the version of
the game.
A build that is not a release says "ПРОБНА ВЕРЗИЈА" there.
`?` or `H` shows the keys in the side panel, and shows the hex and its unit
again.
A key that moves the frame ends the help as well.

## Orders

Each unit takes one order in a turn.

| Key | Serbian | English | What it does |
|-----|---------|---------|--------------|
| М | Марш | March | Moves, and stops next to an enemy |
| Н | Напад | Attack | Moves up to half the points, then attacks |
| Т | Топови | Guns | Fires over up to three hexes |
| У | Укопај се | Dig in | +1 defense in each turn, up to +3 |
| О | Одмор | Rest | +3 rest, +1 morale |
| К | Крај потеза | End turn | |

A unit that has had its order is darker until the end of the turn.
`U` and `Y` both dig in, because the Cyrillic У looks like a Y.
The space bar moves the cursor to the next unit without an order.
`K` asks before it ends the turn, and a second `K` confirms it.

For a march a bright spot marks each hex that the unit can go to.
The player moves the cursor there, and `Enter` or `M` starts the march.
`Esc` goes back.

* A unit can go through units of its own side, and stops on a free hex.
* It cannot go through an enemy, and its march ends on a hex next to one.
  An enemy across the Drina or the Sava counts only at a crossing.
* A march costs 1 rest, and 2 when it takes more than 4 points.
* A unit that marches leaves its trenches.
* Towns and heights on the way, and at the end of it, go to the side of the
  unit.

Attacks and fire over a distance come in step 3.

Before an attack the side panel shows the odds and each reason for them.

## Battle

The attacker and the defender choose at the same time in each round.

| Attacker | Defender |
|----------|----------|
| Charge | Hold |
| Fire | Fire |
| Guns | Counterattack |
| Withdraw | Withdraw |

The power of a side is its strength, multiplied by morale and rest, plus
guns and ammunition, plus the terrain for the defender.
A table with eight columns for the odds and a die with sixteen sides give the
losses of men and morale.
A battle ends after three rounds, or when one side withdraws or runs.
The winner may take the hex.

A neighbor of the attacked unit that did not fight in this turn adds a part of
its power.

All numbers are whole numbers.
The die is a pseudorandom generator whose state is part of a saved game, so a
test can repeat a whole game.

## What a player sees

A unit sees two hexes far, three from a mountain, and one at night.
Cavalry sees one more.
An enemy that somebody has seen, and no longer sees, stays on the map as "?"
where it was.

## Supply

Each side has sources at the edge of the map.
At dawn a unit gets ammunition and rest when a way of at most twelve points
leads from it to a source or to a road that leads there, without a hex next to
an enemy.
A unit without supply for two days loses morale.

## The end

Towns and named heights, such as Trojan, Kosanin Grad and Velika Glava, have
points.
The Serbian player wins when no enemy is left east of the Drina, or has the
most points after the last day.
Until battles come in step 3, only the points after the last day count.
The side panel shows the points of the side that gives orders.
The telegram at the end of each day names the changes, the losses and the
points.

## The computer as a player

The computer plays either side, with the same rules and the same sight.
It gives each of its units a goal, a height or a town to take or to hold, and
looks at every order of every unit for its value toward that goal.
A turn may take at most 20 seconds on the real computer.
Three levels of skill differ in how much it looks at, never in the dice.

## Languages

Serbian in Cyrillic is the first language, and English is the second.
All text is in tables, one for each language, and a test checks that each text
fits its place.
The letters come from our own font of 8 by 8 pixels, in `data/font.txt`.

## Sound

The title plays our own arrangement of "March on the Drina", which Stanislav
Binički wrote after the battle, for the AY-3-8912 sound card.
The words from 1964 are not used.
Without the sound card the beeper plays the melody.
The game has sounds for marching, rifles, guns and the telegraph.

## Diskette

* `drina.img` starts the game when the computer is switched on.
  It has our own boot sector and loader, and no system of others on it.
* The boot ROM reads the boot sector to 8000h and jumps to it.
  The boot sector moves itself to FC00h and maps RAM over the whole address
  space.
  It reads the picture of the map from the next 32 sectors and copies it to
  the video memory, then reads the game to 100h, stops the motor, and starts
  the game.
  It reads one side of a track with each command, without interrupts.
  The game runs about 6 seconds after the computer is switched on.
* The game has the computer to itself: it reads the keyboard from the serial
  port, and it uses no CP/M.
* The map without units is drawn when the game is built, and the diskette
  carries it as the video memory takes it.
  So it costs the program no memory.
  The game saves what the cursor covers before it draws the cursor, and
  puts it back when the cursor leaves.
  It does the same for units, and for the marks of a march.
* Saved games are on the same diskette, in five places.
* `drina.com` is the same game for a CP/M diskette, if the program stays small
  enough for it.
  It would have to draw the map itself, because a CP/M program cannot use
  the picture on the diskette.

## How it is written

* The rules, the computer player and the screens are in C, for SDCC.
* Drawing, sound, keyboard and disk are in HD64180 assembly.
* The rules do not draw, so that the tests can run them alone.
* Map, units, texts, font and pictures are data that host tools in Rust make
  from readable files.
* The tests run the game in the simulator from
  [tim011-rom](https://github.com/filmil/tim011-rom).

## Steps

1. The map on the screen, a cursor, and the units.
2. Orders and marches, turns, and two players at one keyboard, and then
   sight.
3. Battles, supply, weather, and the telegram.
4. The computer as a player.
5. The title, the music and the sounds.
6. Saved games and English.

Each step is a release that can be played.
