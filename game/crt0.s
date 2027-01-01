; SPDX-License-Identifier: Apache-2.0
;
; The start of the game: the boot sector loads it at 100h and jumps there,
; with all of the 64 KB mapped to RAM. This file also fixes the order of the
; areas, so that the linker lays them out one after the other.

	.module crt0
	.hd64

	.globl	_main
	.globl	s__INITIALIZER
	.globl	l__INITIALIZER
	.globl	s__INITIALIZED
	.globl	s__DATA
	.globl	s__END

	.area	_HEADER (ABS)
	.org	0x100
	jp	start

	; The order of the areas in memory.
	.area	_CODE
	.area	_HOME
	.area	_GSINIT
	.area	_GSFINAL
	.area	_IMAGE
	.area	_INITIALIZER
	.area	_INITIALIZED
	.area	_DATA
	.area	_BSS
	.area	_HEAP
	.area	_END

	.area	_CODE
start:
	di
	ld	sp,#0
	; The variables that C gives a value get it from their copy.
	ld	bc,#l__INITIALIZER
	ld	a,b
	or	c
	jr	z,1$
	ld	hl,#s__INITIALIZER
	ld	de,#s__INITIALIZED
	ldir
1$:	; The other variables start as zeros: all from _DATA to the end.
	ld	hl,#s__DATA
	ld	bc,#s__END
	ld	a,l
	cp	c
	jr	nz,2$
	ld	a,h
	cp	b
	jr	z,4$
2$:	ld	(hl),#0
	inc	hl
	ld	a,l
	cp	c
	jr	nz,2$
	ld	a,h
	cp	b
	jr	nz,2$
4$:	call	gsinit
	call	_main
3$:	halt
	jr	3$

	.area	_GSINIT
gsinit:
	.area	_GSFINAL
	ret

	.area	_END
	; The end of the program's memory.
