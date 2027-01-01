/* SPDX-License-Identifier: Apache-2.0 */
/* Марш на Дрину: step 1, the map, the cursor and the units. */

#include "game.h"

/* Set once the first screen is drawn; the tests wait for it. */
uint8_t started;
/* The help is in the side panel until a key moves the cursor. */
uint8_t help = 1;

void main(void)
{
    uint8_t dir;
    rules_init();
    draw_screen();
    started = 1;
    for (;;) {
        kbd_poll();
        if (!key)
            continue;
        if (key_is_help(key)) {
            help = !help;
            draw_panel();
            continue;
        }
        dir = key_direction(key);
        if (dir == NONE)
            continue;
        help = 0;
        if (!cursor_move(dir))
            continue;
        erase_cursor();
        draw_cursor();
        draw_panel();
    }
}
