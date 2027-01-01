/* SPDX-License-Identifier: Apache-2.0 */
/* Марш на Дрину: step 2, orders, marches and turns for two players. */

#include "game.h"

#define KEY_ENTER 0x0d
#define KEY_ESC 0x1b

/* Set once the first screen is drawn; the tests wait for it. */
uint8_t started;
/* The help is in the side panel until a key moves the cursor. */
uint8_t help = 1;
/* The unit whose march is being chosen, or NONE. */
uint8_t marching = NONE;
/* Whether the end of the turn waits for its confirmation. */
static uint8_t ending;

static void cursor_to(uint8_t col, uint8_t row)
{
    erase_cursor();
    cursor_col = col;
    cursor_row = row;
    draw_cursor();
}

/* The cursor goes to the next unit without an order. */
static void next_unit(void)
{
    uint8_t i = unit_at(cursor_col, cursor_row);
    i = unit_next(i == NONE ? NUNIT - 1 : i);
    if (i == NONE) {
        draw_message(T_MSG_ALL);
        return;
    }
    cursor_to(units[i].col, units[i].row);
    draw_message(T_HELP);
}

static void pause(void)
{
    volatile uint16_t n;
    for (n = 0; n < 4000; n++)
        ;
}

static void march_leave(void)
{
    erase_cursor();
    erase_marks();
    marching = NONE;
}

/* The marching unit goes to the cursor, hex by hex. */
static void march(void)
{
    uint8_t i = marching, k, n;
    if (!march_can(cursor_col, cursor_row)) {
        draw_message(T_MSG_NO_WAY);
        return;
    }
    march_leave();
    n = march_go(i, cursor_col, cursor_row);
    for (k = 0; k < n; k++) {
        erase_unit(i);
        units[i].col = path_col[k];
        units[i].row = path_row[k];
        draw_unit(i);
        pause();
    }
    shade_unit(i);
    draw_cursor();
    draw_message(T_HELP);
}

/* The next side: every unit that is on the map is drawn bright again. */
static void end_turn(void)
{
    uint8_t i;
    turn_end();
    erase_cursor();
    for (i = 0; i < NUNIT; i++)
        erase_unit(i);
    for (i = 0; i < NUNIT; i++) {
        if (units[i].on_map)
            draw_unit(i);
    }
    draw_cursor();
    if (!over) {
        draw_message(side == SIDE_SERBIA ? T_MSG_SERBIA : T_MSG_AUSTRIA);
        return;
    }
    i = side_points(SIDE_SERBIA);
    if (i == side_points(SIDE_AUSTRIA))
        draw_message(T_MSG_DRAW);
    else
        draw_message(i > side_points(SIDE_AUSTRIA) ? T_MSG_WON_SERBIA : T_MSG_WON_AUSTRIA);
}

static void order(uint8_t o)
{
    uint8_t i;
    if (o == ORD_END) {
        ending = 1;
        draw_message(T_MSG_END);
        return;
    }
    if (o == ORD_NEXT) {
        next_unit();
        return;
    }
    i = unit_at(cursor_col, cursor_row);
    if (!unit_ready(i)) {
        draw_message(i != NONE && units[i].side == side ? T_MSG_ORDERED : T_MSG_NOT_YOURS);
        return;
    }
    if (o == ORD_MARCH) {
        march_find(i);
        marching = i;
        erase_cursor();
        draw_marks();
        draw_cursor();
        draw_message(T_MSG_MARCH);
        return;
    }
    if (o == ORD_DIG)
        order_dig(i);
    else
        order_rest(i);
    erase_cursor();
    shade_unit(i);
    draw_cursor();
    draw_message(T_HELP);
}

/* A key when a march is being chosen. */
static void march_key(void)
{
    if (key == KEY_ESC) {
        uint8_t i = marching;
        march_leave();
        cursor_to(units[i].col, units[i].row);
        draw_message(T_HELP);
    } else if (key == KEY_ENTER || key_order(key) == ORD_MARCH) {
        march();
    } else {
        return;
    }
    help = 0;
    draw_panel();
}

static void one_key(void)
{
    uint8_t dir, o;
    if (ending) {
        ending = 0;
        if (key_order(key) == ORD_END)
            end_turn();
        else
            draw_message(T_HELP);
        draw_panel();
        return;
    }
    if (key_is_help(key)) {
        help = !help;
        draw_panel();
        return;
    }
    dir = key_direction(key);
    if (dir != NONE) {
        help = 0;
        if (!over)
            draw_message(marching == NONE ? T_HELP : T_MSG_MARCH);
        if (cursor_move(dir)) {
            erase_cursor();
            draw_cursor();
        }
        draw_panel();
        return;
    }
    if (marching != NONE) {
        march_key();
        return;
    }
    o = key_order(key);
    if (o == ORD_NONE || over)
        return;
    help = 0;
    order(o);
    draw_panel();
}

void main(void)
{
    rules_init();
    draw_screen();
    started = 1;
    for (;;) {
        kbd_poll();
        if (key)
            one_key();
    }
}
