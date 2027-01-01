; SPDX-License-Identifier: Apache-2.0
;
; The boot sector of the game's diskette.
;
; The boot ROM reads this sector to 8000h and jumps to it, with the motor on,
; the heads at track 0, the controller specified for DMA, and DCNTL set for
; transfers from the disk to memory. See docs/boot-rom-spec.md of
; tim011-rom.
;
; The sector copies itself to FC00h, maps RAM over all 64 KB so that a
; logical address L is the physical address 40000h + L, reads the game to
; 100h, stops the motor and jumps to the game. It reads without interrupts,
; by asking the controller for its state.
;
; The diskette has 80 cylinders, 2 heads and sectors 17 to 21 of 1024
; bytes. The game begins in sector 18 of head 0, cylinder 0, and fills the
; sectors one after the other. mkdisk writes the count of its sectors into
; the bytes at `count`.

	.module boot
	.hd64

FDC_STATUS = 0x80
FDC_DATA = 0x81
FIRST = 17		; the first sector of a track
LAST = 21		; the last sector of a track
GAME = 0x0100		; where the game is loaded and started
HERE = 0xfc00		; where this sector runs

	.area	_CODE
boot:
	jr	start
count:	.dw	0		; sectors of the game; mkdisk fills it in

start:
	di
	ld	hl,#0x8000
	ld	de,#HERE
	ld	bc,#1024
	ldir
	jp	go

go:
	ld	sp,#0
	; Common area 1 from 1000h and the bank area below it, both with base
	; 40000h: all of the logical space is RAM, and the ROM is gone.
	ld	a,#0x40
	out0	(0x38),a	; CBR
	out0	(0x39),a	; BBR
	ld	a,#0x10
	out0	(0x3a),a	; CBAR
	; 1 memory and 3 I/O wait states, DMA requests by edge, and channel 1
	; from the I/O port to memory, as the ROM leaves it.
	ld	a,#0x6e
	out0	(0x32),a	; DCNTL

	ld	hl,(count)
	ld	(left),hl
	ld	hl,#GAME
	ld	(dest),hl
	xor	a
	ld	(cyl),a
	ld	(head),a
	ld	a,#FIRST + 1
	ld	(sector),a

next:	; Reads the sectors of one head of one cylinder.
	ld	hl,(left)
	ld	a,h
	or	l
	jp	z,done
	; n = the sectors left on this track, but no more than the game needs.
	ld	a,(sector)
	ld	b,a
	ld	a,#LAST + 1
	sub	b
	ld	c,a
	ld	a,h
	or	a
	jr	nz,1$
	ld	a,l
	cp	c
	jr	nc,1$
	ld	c,a
1$:	ld	a,c
	ld	(n),a

	; DMA channel 1: from the controller to dest, n * 1024 bytes.
	ld	hl,(dest)
	ld	a,l
	out0	(0x28),a
	ld	a,h
	out0	(0x29),a
	ld	a,#4
	out0	(0x2a),a
	ld	a,#0xa0
	out0	(0x2b),a
	xor	a
	out0	(0x2c),a
	out0	(0x2e),a
	ld	a,(n)
	add	a,a
	add	a,a
	out0	(0x2f),a
	ld	a,#0x80
	out0	(0x30),a

	; Read Data, MFM, without multi-track: head, cylinder, first and last
	; sector, size code 3.
	ld	a,#0x46
	call	put
	ld	a,(head)
	add	a,a
	add	a,a
	call	put
	ld	a,(cyl)
	call	put
	ld	a,(head)
	call	put
	ld	a,(sector)
	call	put
	ld	a,#3
	call	put
	ld	a,(sector)
	ld	b,a
	ld	a,(n)
	add	a,b
	dec	a
	call	put
	ld	a,#0x0e
	call	put
	ld	a,#0xff
	call	put
	; The result: ST0, ST1, ST2, C, H, R, N.
	call	get
	ld	b,a
	call	get
	ld	c,a
	call	get
	or	a
	jp	nz,fail		; ST2: a CRC error or a wrong cylinder
	ld	e,#4
2$:	call	get
	dec	e
	jr	nz,2$
	; A normal end, or the end of the track, which the controller reports
	; when the DMA channel did not end it.
	ld	a,b
	and	#0xc0
	jr	nz,5$
	ld	a,c
	or	a
	jr	z,3$
	jp	fail
5$:	cp	#0x40
	jp	nz,fail
	ld	a,c
	cp	#0x80
	jp	nz,fail
3$:	; The DMA channel must have moved every byte.
	in0	a,(0x30)
	bit	7,a
	jp	nz,fail

	; dest += n * 1024, left -= n
	ld	a,(n)
	ld	c,a
	add	a,a
	add	a,a
	ld	b,a
	ld	hl,(dest)
	ld	a,h
	add	a,b
	ld	h,a
	ld	(dest),hl
	ld	hl,(left)
	ld	b,#0
	or	a
	sbc	hl,bc
	ld	(left),hl
	; The next head, or the next cylinder.
	ld	a,#FIRST
	ld	(sector),a
	ld	a,(head)
	xor	#1
	ld	(head),a
	jp	nz,next
	ld	hl,(left)
	ld	a,h
	or	l
	jp	z,done
	ld	a,(cyl)
	inc	a
	ld	(cyl),a
	; Seek, and ask for the state until the seek has ended.
	ld	a,#0x0f
	call	put
	xor	a
	call	put
	ld	a,(cyl)
	call	put
4$:	ld	a,#0x08
	call	put
	call	get
	cp	#0x80
	jr	z,4$		; no interrupt yet: a result of one byte
	ld	b,a
	call	get
	ld	c,a
	bit	5,b
	jr	z,4$
	; The seek must end normally, on the cylinder asked for.
	ld	a,b
	and	#0xc0
	jp	nz,fail
	ld	a,(cyl)
	cp	c
	jp	nz,fail
	jp	next

done:	; The motor stops when its line goes to 0.
	xor	a
	out0	(0x0b),a
	ld	a,#0x10
	out0	(0x0a),a
	jp	GAME

fail:	; A sector that cannot be read: the computer stops.
	halt
	jp	fail

; Sends the byte in A to the controller.
put:	ld	d,a
1$:	in0	a,(FDC_STATUS)
	and	#0xc0
	cp	#0x80
	jr	nz,1$
	ld	a,d
	out0	(FDC_DATA),a
	ret

; Reads a result byte from the controller into A.
get:	in0	a,(FDC_STATUS)
	and	#0xc0
	cp	#0xc0
	jr	nz,get
	in0	a,(FDC_DATA)
	ret

left:	.dw	0
dest:	.dw	0
cyl:	.db	0
head:	.db	0
sector:	.db	0
n:	.db	0
