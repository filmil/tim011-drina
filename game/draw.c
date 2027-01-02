/* SPDX-License-Identifier: Apache-2.0 */
/* The screen: the map, the units, the cursor and the side panel. */

#include "game.h"

/* The side panel begins at this column of bytes. */
#define PANEL_COL 97
#define PANEL_END 128
#define MAP_COLS (MAP_RIGHT / 4)

/* A nibble of a letter row as a byte of four bright pixels, the leftmost
   pixel in the lowest bits. */
static const uint8_t spread[16] = {
    0x00, 0xc0, 0x30, 0xf0, 0x0c, 0xcc, 0x3c, 0xfc,
    0x03, 0xc3, 0x33, 0xf3, 0x0f, 0xcf, 0x3f, 0xff,
};

static uint8_t letter[16];
/* 0xff draws letters dark on a bright ground. */
static uint8_t inverse;

/* The pixel of the center of a hex. */
static uint16_t hex_x(uint8_t col, uint8_t row)
{
    return col * 24 + 12 + ((row & 1) ? 12 : 0);
}

static uint8_t hex_y(uint8_t row)
{
    return row * 14 + 9;
}

/* A letter at byte column `col` and row `row`. */
static void glyph(uint8_t col, uint8_t row, uint8_t code, uint8_t level)
{
    uint8_t i, bits;
    const uint8_t *g = glyphs[code];
    /* Past the last column the ports are not video memory any more. */
    if (col > PANEL_END - 2)
        return;
    for (i = 0; i < 8; i++) {
        bits = g[i];
        letter[i] = (spread[bits >> 4] & level) ^ inverse;
        letter[8 + i] = (spread[bits & 15] & level) ^ inverse;
    }
    vx = col;
    vy = row;
    vw = 2;
    vh = 8;
    vsrc = letter;
    vstride = 8;
    vmode = V_COPY;
    vblit();
}

/* A text; a new line goes 9 rows down, back to `col`. Returns the column
   after the last letter. */
static uint8_t text(uint8_t col, uint8_t row, const uint8_t *t, uint8_t level)
{
    uint8_t c = col;
    for (; *t != G_END; t++) {
        if (*t == G_NEWLINE) {
            c = col;
            row += 9;
            continue;
        }
        glyph(c, row, *t, level);
        c += 2;
    }
    return c;
}

static uint8_t number(uint8_t col, uint8_t row, uint16_t n, uint8_t level)
{
    uint8_t digits[5], k = 0;
    do {
        digits[k++] = n % 10;
        n /= 10;
    } while (n);
    while (k) {
        glyph(col, row, G_0 + digits[--k], level);
        col += 2;
    }
    return col;
}

static void fill(uint8_t col, uint8_t row, uint8_t w, uint8_t h, uint8_t value)
{
    vx = col;
    vy = row;
    vw = w;
    vh = h;
    vfv = value;
    vmode = V_FILL;
    vblit();
}

/* Ten segments of a bar, `value` of them bright. */
static void bar(uint8_t col, uint8_t row, uint8_t value)
{
    uint8_t i;
    for (i = 0; i < 10; i++)
        fill(col + i, row, 1, 7, i < value ? 0x3f : 0x15);
}

/* Where each unit is drawn, as video column and row, and what it covers. */
#define UNIT_BYTES (UNIT_W / 4 * UNIT_H)
static uint8_t unit_x[NUNIT], unit_y[NUNIT], unit_shown[NUNIT];
static uint8_t under_unit[NUNIT][UNIT_BYTES];

static void unit_blit(uint8_t i, uint8_t mode, uint8_t *src)
{
    vx = unit_x[i];
    vy = unit_y[i];
    vw = UNIT_W / 4;
    vh = UNIT_H;
    vsrc = src;
    vstride = UNIT_H;
    vmode = mode;
    vblit();
}

static uint8_t *unit_picture(uint8_t i)
{
    return (uint8_t *)unit_pictures[units[i].side * 3 + units[i].kind];
}

void draw_unit(uint8_t i)
{
    if (unit_shown[i])
        return;
    unit_x[i] = (hex_x(units[i].col, units[i].row) - UNIT_W / 2) / 4;
    unit_y[i] = hex_y(units[i].row) - UNIT_H / 2;
    unit_blit(i, V_SAVE, under_unit[i]);
    unit_blit(i, V_COPY, unit_picture(i));
    unit_shown[i] = 1;
}

void erase_unit(uint8_t i)
{
    if (!unit_shown[i])
        return;
    unit_blit(i, V_COPY, under_unit[i]);
    unit_shown[i] = 0;
}

void shade_unit(uint8_t i)
{
    static uint8_t shaded[UNIT_BYTES];
    const uint8_t *p = unit_picture(i);
    uint8_t k;
    if (!unit_shown[i])
        return;
    for (k = 0; k < UNIT_BYTES; k++)
        shaded[k] = p[k] & MID;
    unit_blit(i, V_COPY, shaded);
}

/* A mark is a bright spot with a dark row above and below it, in the middle
   of a hex. */
#define MARK_H 5
static const uint8_t mark[MARK_H] = {0, 0xff, 0xff, 0xff, 0};
static uint8_t under_mark[NROW][NCOL][MARK_H];
static uint8_t marks_shown;
/* The hexes that have a mark. */
static uint8_t marked[NROW][NCOL];

static void marks_blit(uint8_t shown)
{
    uint8_t c, r;
    for (r = 0; r < NROW; r++) {
        for (c = 0; c < NCOL; c++) {
            if (shown)
                marked[r][c] = march_can(c, r);
            if (!marked[r][c])
                continue;
            vx = hex_x(c, r) / 4;
            vy = hex_y(r) - MARK_H / 2;
            vw = 1;
            vh = MARK_H;
            vstride = MARK_H;
            vsrc = under_mark[r][c];
            vmode = shown ? V_SAVE : V_COPY;
            vblit();
            if (!shown)
                continue;
            vsrc = (uint8_t *)mark;
            vmode = V_COPY;
            vblit();
        }
    }
    marks_shown = shown;
}

void draw_marks(void)
{
    if (!marks_shown)
        marks_blit(1);
}

void erase_marks(void)
{
    if (marks_shown)
        marks_blit(0);
}

/* The block of the cursor around a hex, cut to the map: its first column
   and row, its size, and how much of the picture is cut off at the left
   and at the top. */
static uint8_t cur_col, cur_row, cur_w, cur_h, cut_left, cut_top;

static void cursor_block(uint8_t col, uint8_t row)
{
    int16_t x = (int16_t)hex_x(col, row) / 4 - CURSOR_W / 8;
    int16_t y = (int16_t)hex_y(row) - CURSOR_H / 2;
    int16_t w = CURSOR_W / 4, h = CURSOR_H;
    cut_left = cut_top = 0;
    if (x < 0) {
        cut_left = -x;
        w += x;
        x = 0;
    }
    if (x + w > MAP_COLS)
        w = MAP_COLS - x;
    if (y < 0) {
        cut_top = -y;
        h += y;
        y = 0;
    }
    if (y + h > MAP_BOTTOM)
        h = MAP_BOTTOM - y;
    cur_col = x;
    cur_row = y;
    cur_w = w;
    cur_h = h;
}

/* What the cursor covers, saved before it is drawn. */
static uint8_t under_cursor[CURSOR_W / 4 * CURSOR_H];

static void cursor_blit(uint8_t mode, uint8_t *src)
{
    vx = cur_col;
    vy = cur_row;
    vw = cur_w;
    vh = cur_h;
    vsrc = src;
    vstride = CURSOR_H;
    vmode = mode;
    vblit();
}

/* Whether the cursor is on the screen, with what it covers saved. */
static uint8_t cursor_shown;

void draw_cursor(void)
{
    if (cursor_shown)
        return;
    cursor_block(cursor_col, cursor_row);
    cursor_blit(V_SAVE, under_cursor);
    cursor_blit(V_OR, (uint8_t *)cursor_picture + cut_left * CURSOR_H + cut_top);
    cursor_shown = 1;
}

/* Takes the cursor away: what it covered comes back. */
void erase_cursor(void)
{
    if (!cursor_shown)
        return;
    cursor_blit(V_COPY, under_cursor);
    cursor_shown = 0;
}

void draw_message(uint8_t t)
{
    static uint8_t shown = NONE;
    if (t == shown)
        return;
    shown = t;
    fill(0, 248, 128, 8, 0);
    text(0, 248, texts[t], t == T_HELP ? MID : BRIGHT);
}

/* The screen after the boot sector has put the map on it: the units, the
   cursor, the line of messages and the side panel. */
void draw_screen(void)
{
    uint8_t i;
    for (i = 0; i < NUNIT; i++) {
        if (units[i].on_map)
            draw_unit(i);
    }
    draw_cursor();
    draw_message(T_HELP);
    draw_panel();
}

/* The keys, in the side panel below the date. */
static void draw_help(void)
{
    text(PANEL_COL, 30, texts[T_HELP_TITLE], BRIGHT);
    text(PANEL_COL, 40, texts[T_HELP_MOVE], MID);
    text(PANEL_COL + 2, 60, texts[T_HELP_KEYPAD], BRIGHT);
    text(PANEL_COL + 14, 69, texts[T_HELP_OR], MID);
    text(PANEL_COL + 21, 60, texts[T_HELP_LETTERS], BRIGHT);
    text(PANEL_COL, 96, texts[T_HELP_ROWS], MID);
    text(PANEL_COL, 129, texts[T_HELP_KEY], MID);
    text(PANEL_COL, 146, texts[T_HELP_ORDERS], MID);
    text(PANEL_COL, 203, texts[T_VERSION], MID);
}

/* An order that the player can give: its first letter is the key. */
static void menu(uint8_t row, uint8_t t)
{
    uint8_t first[2];
    fill(PANEL_COL, row - 1, 2, 10, BRIGHT);
    first[0] = texts[t][0];
    first[1] = G_END;
    inverse = 0xff;
    text(PANEL_COL, row, first, BRIGHT);
    inverse = 0;
    text(PANEL_COL + 3, row, texts[t] + 1, BRIGHT);
}

/* The points of the way from the marching unit to the cursor. */
static void draw_way(void)
{
    uint8_t c;
    if (!march_can(cursor_col, cursor_row))
        return;
    c = text(PANEL_COL, 200, texts[T_WAY], MID);
    c = number(c + 2, 200, march_cost[cursor_row][cursor_col], BRIGHT);
    c = text(c + 2, 200, texts[T_OF], MID);
    number(c + 2, 200, unit_points(marching), BRIGHT);
}

/* A side and the points of its places. */
static void draw_points(uint8_t row, uint8_t s)
{
    uint8_t c;
    text(PANEL_COL, row, texts[s == SIDE_SERBIA ? T_SERBIA : T_AUSTRIA], BRIGHT);
    c = number(PANEL_COL, row + 10, side_points(s), MID);
    text(c + 2, row + 10, texts[T_POINTS], MID);
}

/* The side panel: the date, the hex under the cursor and its unit. */
void draw_panel(void)
{
    uint8_t c, p, u;
    const unit_t *un;
    fill(PANEL_COL, 0, PANEL_END - PANEL_COL, 26, 0);
    fill(PANEL_COL, 27, PANEL_END - PANEL_COL, 29, 0);
    fill(PANEL_COL, 57, PANEL_END - PANEL_COL, (uint8_t)(MAP_BOTTOM - 57), 0);

    c = number(PANEL_COL, 4, 15 + turn / 3, BRIGHT);
    glyph(c, 4, G_DOT, BRIGHT);
    text(c + 4, 4, texts[T_MONTH], BRIGHT);
    text(PANEL_COL, 14, texts[T_MORNING + turn % 3], BRIGHT);

    /* The side that gives orders and the points of its places, or both
       sides when the battle is over. */
    if (over) {
        draw_points(206, SIDE_SERBIA);
        draw_points(226, SIDE_AUSTRIA);
    } else {
        text(PANEL_COL, 215, texts[T_MOVES], MID);
        draw_points(225, side);
    }

    if (help) {
        draw_help();
        return;
    }
    text(PANEL_COL, 30, texts[T_PLAIN + terrain[cursor_row][cursor_col]], MID);
    p = place_at(cursor_col, cursor_row);
    if (p != NONE) {
        text(PANEL_COL, 39, texts[places[p].name], BRIGHT);
        c = number(PANEL_COL, 48, places[p].points, MID);
        text(c + 2, 48, texts[T_POINTS], MID);
    }

    if (marching != NONE)
        draw_way();
    u = unit_at(cursor_col, cursor_row);
    if (u == NONE)
        return;
    un = &units[u];
    text(PANEL_COL, 60, texts[un->side == SIDE_SERBIA ? T_SERBIA : T_AUSTRIA], MID);
    text(PANEL_COL, 70, texts[unit_info[u].name], BRIGHT);
    text(PANEL_COL, 102, texts[T_STRENGTH], MID);
    c = number(PANEL_COL + 16, 102, un->strength, BRIGHT);
    glyph(c, 102, G_0, BRIGHT);
    glyph(c + 2, 102, G_0, BRIGHT);
    text(PANEL_COL, 111, texts[T_GUNS], MID);
    number(PANEL_COL + 16, 111, un->guns, BRIGHT);
    text(PANEL_COL, 120, texts[T_MORALE], MID);
    bar(PANEL_COL + 17, 120, un->morale);
    text(PANEL_COL, 129, texts[T_REST], MID);
    bar(PANEL_COL + 17, 129, un->rest);
    text(PANEL_COL, 138, texts[T_AMMUNITION], MID);
    bar(PANEL_COL + 17, 138, un->ammunition);
    if (un->dug) {
        c = text(PANEL_COL, 147, texts[T_DUG], MID);
        number(c + 2, 147, un->dug, BRIGHT);
    }
    if (marching != NONE || un->side != side || over)
        return;
    if (un->ordered) {
        text(PANEL_COL, 161, texts[T_ORDERED], MID);
        return;
    }
    menu(161, T_MARCH);
    menu(172, T_DIG);
    menu(183, T_REST_ORDER);
    menu(194, T_END);
}
