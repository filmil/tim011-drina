/* SPDX-License-Identifier: Apache-2.0 */
/* The parts of the game that touch the hardware. */
#ifndef GAME_H
#define GAME_H

#include <stdint.h>

#include "rules.h"

/* video.s */
extern uint8_t vx, vy, vw, vh, vmode, vfv;
extern const uint8_t *vsrc;
extern uint16_t vstride;
void vblit(void);
enum { V_COPY, V_OR, V_FILL };

/* sys.s */
extern uint8_t key;
void kbd_poll(void);

/* image.s: the map without units, column by column, 256 rows each. */
extern const uint8_t screen_image[];

/* Levels of a pixel, as a byte of four pixels. */
#define DIM 0x55
#define MID 0xaa
#define BRIGHT 0xff

/* draw.c */
void draw_screen(void);
void draw_cursor(void);
void erase_cursor(uint8_t col, uint8_t row);
void draw_panel(void);

#endif
