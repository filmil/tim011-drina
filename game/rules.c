/* SPDX-License-Identifier: Apache-2.0 */

#include "rules.h"

unit_t units[NUNIT];
uint8_t turn;
uint8_t cursor_col, cursor_row;

void rules_init(void)
{
    uint8_t i;
    const unit_info_t *u;
    turn = 0;
    for (i = 0; i < NUNIT; i++) {
        u = &unit_info[i];
        units[i].side = u->side;
        units[i].kind = u->kind;
        units[i].col = u->col;
        units[i].row = u->row;
        units[i].strength = u->strength;
        units[i].guns = u->guns;
        units[i].morale = u->morale;
        units[i].rest = u->rest;
        units[i].ammunition = u->ammunition;
        units[i].on_map = u->when == 0;
    }
    /* The cursor starts on the first Serbian unit. */
    cursor_col = NCOL / 2;
    cursor_row = NROW / 2;
    for (i = 0; i < NUNIT; i++) {
        if (units[i].on_map && units[i].side == SIDE_SERBIA) {
            cursor_col = units[i].col;
            cursor_row = units[i].row;
            break;
        }
    }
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
