/* SPDX-License-Identifier: Apache-2.0 */
/* Марш на Дрину: step 1, the map, the cursor and the units. */

#include "game.h"

/* Set once the first screen is drawn; the tests wait for it. */
uint8_t started;

void main(void)
{
    uint8_t dir, col, row;
    rules_init();
    draw_screen();
    started = 1;
    for (;;) {
        kbd_poll();
        if (!key)
            continue;
        dir = key_direction(key);
        if (dir == NONE)
            continue;
        col = cursor_col;
        row = cursor_row;
        if (!cursor_move(dir))
            continue;
        erase_cursor(col, row);
        draw_cursor();
        draw_panel();
    }
}
