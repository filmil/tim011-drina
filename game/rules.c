/* SPDX-License-Identifier: Apache-2.0 */

#include "rules.h"

unit_t units[NUNIT];
uint8_t turn;
uint8_t side, over;
uint8_t place_side[NPLACE];
uint8_t cursor_col, cursor_row;
uint8_t march_cost[NROW][NCOL];
uint8_t path_col[MAX_POINTS], path_row[MAX_POINTS];
/* The unit of the last march_find, or NONE when it is out of date. */
static uint8_t march_unit;

/* The cursor goes to the first unit that can take an order. */
static void cursor_first(void)
{
    uint8_t i = unit_next(NUNIT - 1);
    if (i != NONE) {
        cursor_col = units[i].col;
        cursor_row = units[i].row;
    }
}

/* The edges of a hex that a unit can go over: those without a big river,
   and the crossings. */
static uint8_t open_edges(uint8_t col, uint8_t row)
{
    return ~big_rivers[row][col] | crossings[row][col];
}

/* A place on a hex goes to a side. */
static void take_place(uint8_t col, uint8_t row, uint8_t s)
{
    uint8_t p = place_at(col, row);
    if (p != NONE)
        place_side[p] = s;
}

/* The units of a side whose turn has come enter the map. When another unit is on the
   hex, they enter on a neighbor of it, and when there is no room, they wait
   for the next turn. */
static void arrive(uint8_t s)
{
    uint8_t i, d, c, r, edges;
    for (i = 0; i < NUNIT; i++) {
        if (units[i].side != s || units[i].arrived || unit_info[i].when > turn)
            continue;
        c = unit_info[i].col;
        r = unit_info[i].row;
        edges = ~big_rivers[r][c];
        for (d = 0; unit_at(c, r) != NONE && d < 6; d++) {
            c = unit_info[i].col;
            r = unit_info[i].row;
            if (!(edges & (1 << d)) || !hex_step(&c, &r, d) || !hex_in_game(c, r)) {
                c = unit_info[i].col;
                r = unit_info[i].row;
            }
        }
        if (unit_at(c, r) != NONE)
            continue;
        units[i].col = c;
        units[i].row = r;
        units[i].on_map = 1;
        units[i].arrived = 1;
        take_place(c, r, s);
    }
}

void rules_init(void)
{
    uint8_t i;
    const unit_info_t *u;
    unit_t *n;
    turn = 0;
    side = SIDE_SERBIA;
    over = 0;
    march_unit = NONE;
    for (i = 0; i < NPLACE; i++)
        place_side[i] = places[i].side;
    for (i = 0; i < NUNIT; i++) {
        u = &unit_info[i];
        n = &units[i];
        n->side = u->side;
        n->kind = u->kind;
        n->col = u->col;
        n->row = u->row;
        n->strength = u->strength;
        n->guns = u->guns;
        n->morale = u->morale;
        n->rest = u->rest;
        n->ammunition = u->ammunition;
        n->on_map = 0;
        n->dug = 0;
        n->ordered = 0;
        n->arrived = 0;
    }
    arrive(SIDE_SERBIA);
    arrive(SIDE_AUSTRIA);
    cursor_first();
}

uint8_t hex_in_game(uint8_t col, uint8_t row)
{
    return col < NCOL && row < NROW && terrain[row][col] != TR_OUTSIDE;
}

uint8_t hex_step(uint8_t *col, uint8_t *row, uint8_t dir)
{
    uint8_t c = *col, r = *row, odd = r & 1;
    switch (dir) {
    case D_E:
        c++;
        break;
    case D_W:
        c--;
        break;
    case D_NE:
        c += odd;
        r--;
        break;
    case D_NW:
        c -= !odd;
        r--;
        break;
    case D_SE:
        c += odd;
        r++;
        break;
    case D_SW:
        c -= !odd;
        r++;
        break;
    case D_N:
        r -= 2;
        break;
    case D_S:
        r += 2;
        break;
    default:
        return 0;
    }
    /* Going below 0 wraps to a large number, which is off the grid too. */
    if (c >= NCOL || r >= NROW)
        return 0;
    *col = c;
    *row = r;
    return 1;
}

uint8_t unit_at(uint8_t col, uint8_t row)
{
    uint8_t i;
    for (i = 0; i < NUNIT; i++) {
        if (units[i].on_map && units[i].col == col && units[i].row == row)
            return i;
    }
    return NONE;
}

uint8_t place_at(uint8_t col, uint8_t row)
{
    uint8_t i;
    for (i = 0; i < NPLACE; i++) {
        if (places[i].col == col && places[i].row == row)
            return i;
    }
    return NONE;
}

uint8_t key_direction(uint8_t key)
{
    /* The arrow keys send C1h to C4h. Up and down go one row in the same
       column, which is another side of the hex in odd rows than in even
       ones. So the arrows alone reach every hex. */
    switch (key) {
    case 0xc1:
        return (cursor_row & 1) ? D_NW : D_NE;
    case 0xc2:
        return (cursor_row & 1) ? D_SW : D_SE;
    case 0xc3:
        return D_E;
    case 0xc4:
        return D_W;
    }
    /* The keypad sends F0h to F9h; the digits and letters work too, in
       either case. */
    if (key >= 0xf0 && key <= 0xf9)
        key -= 0xf0 - '0';
    if (key >= 'a' && key <= 'z')
        key -= 'a' - 'A';
    switch (key) {
    case '6':
    case 'D':
        return D_E;
    case '9':
    case 'E':
        return D_NE;
    case '7':
    case 'Q':
        return D_NW;
    case '4':
    case 'A':
        return D_W;
    case '1':
    case 'Z':
        return D_SW;
    case '3':
    case 'C':
        return D_SE;
    case '8':
    case 'W':
        return D_N;
    case '2':
    case 'X':
        return D_S;
    }
    return NONE;
}

uint8_t key_is_help(uint8_t key)
{
    return key == '?' || key == '/' || key == 'h' || key == 'H';
}

uint8_t cursor_move(uint8_t dir)
{
    uint8_t c = cursor_col, r = cursor_row;
    if (!hex_step(&c, &r, dir) || !hex_in_game(c, r))
        return 0;
    cursor_col = c;
    cursor_row = r;
    return 1;
}

uint8_t key_order(uint8_t key)
{
    if (key >= 'a' && key <= 'z')
        key -= 'a' - 'A';
    switch (key) {
    case 'M':
        return ORD_MARCH;
    case 'U':
    case 'Y': /* looks like the Cyrillic letter of the order */
        return ORD_DIG;
    case 'O':
        return ORD_REST;
    case 'K':
        return ORD_END;
    case ' ':
        return ORD_NEXT;
    }
    return ORD_NONE;
}

uint8_t unit_ready(uint8_t i)
{
    return i < NUNIT && !over && units[i].on_map && units[i].side == side && !units[i].ordered;
}

uint8_t unit_points(uint8_t i)
{
    static const uint8_t points[3] = {8, MAX_POINTS, 6};
    uint8_t p = points[units[i].kind];
    return units[i].rest <= 3 ? p / 2 : p;
}

uint8_t unit_next(uint8_t i)
{
    uint8_t n;
    for (n = 0; n < NUNIT; n++) {
        if (++i >= NUNIT)
            i = 0;
        if (unit_ready(i))
            return i;
    }
    return NONE;
}

uint8_t side_points(uint8_t s)
{
    uint8_t i, sum = 0;
    for (i = 0; i < NPLACE; i++) {
        if (place_side[i] == s)
            sum += places[i].points;
    }
    return sum;
}

/* What is on a hex, for a march: a unit of the same side, an enemy, and
   whether an enemy is on a hex next to it. */
#define ON_OWN 1
#define ON_ENEMY 2
#define ON_NEAR 4
static uint8_t on_hex[NROW][NCOL];
/* The direction of the step that reached a hex. */
static uint8_t march_dir[NROW][NCOL];

static void mark_units(uint8_t s)
{
    uint8_t i, d, c, r, edges;
    for (r = 0; r < NROW; r++) {
        for (c = 0; c < NCOL; c++)
            on_hex[r][c] = 0;
    }
    for (i = 0; i < NUNIT; i++) {
        if (!units[i].on_map)
            continue;
        if (units[i].side == s) {
            on_hex[units[i].row][units[i].col] |= ON_OWN;
            continue;
        }
        on_hex[units[i].row][units[i].col] |= ON_ENEMY;
        edges = open_edges(units[i].col, units[i].row);
        for (d = 0; d < 6; d++) {
            c = units[i].col;
            r = units[i].row;
            if ((edges & (1 << d)) && hex_step(&c, &r, d))
                on_hex[r][c] |= ON_NEAR;
        }
    }
}

/* Tries the steps from a hex that takes `cost` points to reach. */
static void march_from(uint8_t col, uint8_t row, uint8_t cost, uint8_t points)
{
    static const uint8_t enter[5] = {2, 3, 3, 4, 2};
    uint8_t d, bit, c, r, t;
    for (d = 0; d < 6; d++) {
        bit = 1 << d;
        c = col;
        r = row;
        if (!hex_step(&c, &r, d) || !hex_in_game(c, r) || (on_hex[r][c] & ON_ENEMY))
            continue;
        if (big_rivers[row][col] & bit) {
            /* All the points, so only as the first step. */
            if (cost || !(crossings[row][col] & bit))
                continue;
            t = points;
        } else if (roads[row][col] & bit) {
            t = cost + 1;
        } else {
            t = cost + enter[terrain[r][c]];
            if (small_rivers[row][col] & bit)
                t += 2;
        }
        if (t <= points && t < march_cost[r][c]) {
            march_cost[r][c] = t;
            march_dir[r][c] = d;
        }
    }
}

void march_find(uint8_t i)
{
    uint8_t c, r, cost, points = unit_points(i);
    march_unit = i;
    mark_units(units[i].side);
    for (r = 0; r < NROW; r++) {
        for (c = 0; c < NCOL; c++)
            march_cost[r][c] = NONE;
    }
    march_cost[units[i].row][units[i].col] = 0;
    /* Every step costs something, so the hexes of one cost are final when
       all the cheaper ones are done. A march ends next to an enemy. */
    for (cost = 0; cost < points; cost++) {
        for (r = 0; r < NROW; r++) {
            for (c = 0; c < NCOL; c++) {
                if (march_cost[r][c] == cost && (!cost || !(on_hex[r][c] & ON_NEAR)))
                    march_from(c, r, cost, points);
            }
        }
    }
}

uint8_t march_can(uint8_t col, uint8_t row)
{
    return march_unit != NONE && hex_in_game(col, row) && march_cost[row][col] != NONE && !(on_hex[row][col] & ON_OWN);
}

uint8_t march_go(uint8_t i, uint8_t col, uint8_t row)
{
    uint8_t n, k, c, r;
    unit_t *u = &units[i];
    if (march_unit != i || !unit_ready(i) || !march_can(col, row))
        return 0;
    /* A long march tires more. */
    k = march_cost[row][col] > 4 ? 2 : 1;
    u->rest = u->rest > k ? u->rest - k : 0;
    /* The steps back from the end, first to count them. */
    c = col;
    r = row;
    for (n = 0; c != u->col || r != u->row; n++)
        hex_step(&c, &r, (march_dir[r][c] + 3) % 6);
    c = col;
    r = row;
    for (k = n; k; k--) {
        path_col[k - 1] = c;
        path_row[k - 1] = r;
        take_place(c, r, u->side);
        hex_step(&c, &r, (march_dir[r][c] + 3) % 6);
    }
    u->col = col;
    u->row = row;
    u->dug = 0;
    u->ordered = 1;
    march_unit = NONE;
    return n;
}

void order_dig(uint8_t i)
{
    if (!unit_ready(i))
        return;
    if (units[i].dug < MAX_DUG)
        units[i].dug++;
    units[i].ordered = 1;
}

void order_rest(uint8_t i)
{
    unit_t *u = &units[i];
    if (!unit_ready(i))
        return;
    u->rest = u->rest + 3 > MAX_REST ? MAX_REST : u->rest + 3;
    if (u->morale < MAX_MORALE)
        u->morale++;
    u->ordered = 1;
}

void turn_end(void)
{
    uint8_t i;
    if (over)
        return;
    for (i = 0; i < NUNIT; i++)
        units[i].ordered = 0;
    march_unit = NONE;
    if (side == SIDE_SERBIA) {
        side = SIDE_AUSTRIA;
    } else if (turn == NTURN - 1) {
        over = 1;
        return;
    } else {
        side = SIDE_SERBIA;
        turn++;
    }
    arrive(side);
    cursor_first();
}
