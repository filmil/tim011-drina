; SPDX-License-Identifier: Apache-2.0
;
; Drawing. The video memory is in I/O space: the byte of column c (4 pixels)
; and row r is at port 8000h + c * 256 + r. The leftmost pixel is in the
; lowest bits.
;
; _vblit works on a block of _vw columns and _vh rows at column _vx and row
; _vy. In mode 0 it copies bytes from _vsrc, and in mode 1 it ORs them onto
; the screen; a column of the source is _vstride bytes from the next. In
; mode 2 it fills the block with _vfv, and in mode 3 it reads the block
; from the screen into _vsrc.

	.module video
	.hd64

	.globl	_vblit
	.globl	_vx, _vy, _vw, _vh, _vsrc, _vstride, _vmode, _vfv

	.area	_DATA
_vx:	.ds	1
_vy:	.ds	1
_vw:	.ds	1
_vh:	.ds	1
_vmode:	.ds	1
_vfv:	.ds	1
_vsrc:	.ds	2
_vstride:
	.ds	2

	.area	_CODE
_vblit:
	ld	a,(_vw)
	or	a
	ret	z
	ld	d,a
	ld	a,(_vh)
	or	a
	ret	z
	ld	hl,(_vsrc)
	ld	a,(_vx)
	or	#0x80
	ld	b,a
col:	push	hl
	ld	a,(_vy)
	ld	c,a
	ld	a,(_vh)
	ld	e,a
	ld	a,(_vmode)
	dec	a
	jr	z,or_col
	dec	a
	jr	z,fill_col
	dec	a
	jr	z,save_col
copy_col:
	ld	a,(hl)
	out	(c),a
	inc	hl
	inc	c
	dec	e
	jr	nz,copy_col
	jr	next_col
or_col:
	in	a,(c)
	or	(hl)
	out	(c),a
	inc	hl
	inc	c
	dec	e
	jr	nz,or_col
	jr	next_col
save_col:
	in	a,(c)
	ld	(hl),a
	inc	hl
	inc	c
	dec	e
	jr	nz,save_col
	jr	next_col
fill_col:
	ld	a,(_vfv)
fill_loop:
	out	(c),a
	inc	c
	dec	e
	jr	nz,fill_loop
next_col:
	pop	hl
	push	de
	ld	de,(_vstride)
	add	hl,de
	pop	de
	inc	b
	dec	d
	jr	nz,col
	ret
