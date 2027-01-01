/* SPDX-License-Identifier: Apache-2.0 */
/* The parts of the game that touch the hardware. */
#ifndef GAME_H
#define GAME_H

#include <stdint.h>

#include "rules.h"

/* video.s */
extern uint8_t vx, vy, vw, vh, vmode, vfv;
/* The source of V_COPY and V_OR, and the target of V_SAVE. */
extern uint8_t *vsrc;
extern uint16_t vstride;
void vblit(void);
enum { V_COPY, V_OR, V_FILL, V_SAVE };

/* sys.s */
extern uint8_t key;
void kbd_poll(void);

/* Levels of a pixel, as a byte of four pixels. */
#define DIM 0x55
#define MID 0xaa
#define BRIGHT 0xff

/* draw.c */
void draw_screen(void);
void draw_cursor(void);
void erase_cursor(void);
void draw_panel(void);
/* A text on the line of messages. */
void draw_message(uint8_t t);
/* A unit where it stands, and away from where it was drawn. Take the cursor
   and the marks away first. */
void draw_unit(uint8_t i);
void erase_unit(uint8_t i);
/* A unit that has had its order is darker. */
void shade_unit(uint8_t i);
/* The marks on the hexes that a march can go to. */
void draw_marks(void);
void erase_marks(void);
/* main.c: whether the side panel shows the help. */
extern uint8_t help;
/* main.c: the unit whose march is being chosen, or NONE. */
extern uint8_t marching;

#endif
