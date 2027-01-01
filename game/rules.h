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
    /* How deep it is dug in, 0 to 3. */
    uint8_t dug;
    /* Whether it has had its order in this turn. */
    uint8_t ordered;
    /* Whether it has come to the map; it may have left it since. */
    uint8_t arrived;
} unit_t;

#define NTURN 30
#define MAX_REST 10
#define MAX_MORALE 10
#define MAX_DUG 3
/* The most points a unit can have, so also the longest march in hexes. */
#define MAX_POINTS 12

extern unit_t units[NUNIT];
/* The turn, from 0: three in a day, morning, afternoon and night. */
extern uint8_t turn;
/* The side that gives orders now. */
extern uint8_t side;
/* Set after the last turn. */
extern uint8_t over;
/* The side that was on each place last. */
extern uint8_t place_side[NPLACE];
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
/* What a key orders, or ORD_NONE. */
enum { ORD_NONE, ORD_MARCH, ORD_DIG, ORD_REST, ORD_END, ORD_NEXT };
uint8_t key_order(uint8_t key);

/* Whether a unit can take an order now. */
uint8_t unit_ready(uint8_t i);
/* The movement points of a unit in this turn. */
uint8_t unit_points(uint8_t i);
/* The next unit after i that can take an order, or NONE. */
uint8_t unit_next(uint8_t i);
/* The points that the places of a side are worth. */
uint8_t side_points(uint8_t s);

/* Finds the hexes that a unit can march to. march_cost has the points it
   takes to each, or NONE. */
extern uint8_t march_cost[NROW][NCOL];
void march_find(uint8_t i);
/* Whether the unit of the last march_find can stop on a hex. */
uint8_t march_can(uint8_t col, uint8_t row);
/* Marches there, and puts the hexes on the way into path_col and path_row.
   Returns how many there are, or 0 when the unit cannot go there. */
extern uint8_t path_col[MAX_POINTS], path_row[MAX_POINTS];
uint8_t march_go(uint8_t i, uint8_t col, uint8_t row);

/* The orders to dig in and to rest. */
void order_dig(uint8_t i);
void order_rest(uint8_t i);
/* Ends the turn of a side. The other one is next, and the cursor goes to
   its first unit. */
void turn_end(void);

/* Moves the cursor; returns 0 when the hex there is not in the game. */
uint8_t cursor_move(uint8_t dir);

#endif
