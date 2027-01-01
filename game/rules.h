/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The rules of the game. They do not touch the hardware, so that the tests
 * can build and run them on the host.
 */
#ifndef RULES_H
#define RULES_H

#include <stdint.h>

#include "data.h"

#define NONE 0xff

/* The directions from a hex: the six neighbors, counterclockwise from the
   east, and two rows straight up or down. */
enum { D_E, D_NE, D_NW, D_W, D_SW, D_SE, D_N, D_S };

/* A unit in the game. */
typedef struct {
    uint8_t side, kind, col, row;
    uint8_t strength, guns, morale, rest, ammunition;
    uint8_t on_map;
} unit_t;

extern unit_t units[NUNIT];
/* The turn, from 0: three in a day, morning, afternoon and night. */
extern uint8_t turn;
/* The hex under the cursor. */
extern uint8_t cursor_col, cursor_row;

void rules_init(void);
uint8_t hex_in_game(uint8_t col, uint8_t row);
/* The neighbor of a hex in a direction, into *col and *row. Returns 0 when
   it is off the grid. */
uint8_t hex_step(uint8_t *col, uint8_t *row, uint8_t dir);
/* The unit on a hex, or NONE. */
uint8_t unit_at(uint8_t col, uint8_t row);
/* The place on a hex, or NONE. */
uint8_t place_at(uint8_t col, uint8_t row);
/* The direction that a key gives the cursor, or NONE. */
uint8_t key_direction(uint8_t key);
/* Whether a key asks for the help. */
uint8_t key_is_help(uint8_t key);
/* Moves the cursor; returns 0 when the hex there is not in the game. */
uint8_t cursor_move(uint8_t dir);

#endif
