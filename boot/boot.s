; SPDX-License-Identifier: Apache-2.0
;
; The boot sector of the game's diskette.
;
; The boot ROM reads this sector to 8000h and jumps to it, with the motor on,
; the heads at track 0, the controller specified for DMA, and DCNTL set for
; transfers from the disk to memory. See docs/boot-rom-spec.md of
; tim011-rom.
;
; The sector copies itself to FC00h and maps RAM over all 64 KB, so that a
; logical address L is the physical address 40000h + L. Then it reads the
; picture of the map to 100h and copies it to the video memory, reads the
; game to 100h over it, stops the motor and jumps to the game. It reads
; without interrupts, by asking the controller for its state.
;
; The diskette has 80 cylinders, 2 heads and sectors 17 to 21 of 1024
; bytes. The picture begins in sector 18 of head 0, cylinder 0, and the game
; follows it; each fills whole sectors one after the other. mkdisk writes
; the count of the game's sectors at `count` (bytes 2 and 3) and that of
; the picture's at `pictures` (bytes 4 and 5). The picture is always 32
; sectors: the whole video memory.

	.module boot
	.hd64

FDC_STATUS = 0x80
FDC_DATA = 0x81
FIRST = 17		; the first sector of a track
LAST = 21		; the last sector of a track
GAME = 0x0100		; where the picture and the game are loaded
HERE = 0xfc00		; where this sector runs

	.area	_CODE
boot:
	jr	start
count:	.dw	0		; sectors of the game; mkdisk fills it in
pictures:
	.dw	0		; sectors of the picture of the map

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

	ld	a,#FIRST + 1
	ld	(sector),a
	ld	hl,(pictures)
	call	load
	call	show
	ld	hl,(count)
	call	load
	; The motor stops when its line goes to 0.
	xor	a
	out0	(0x0b),a
	ld	a,#0x10
	out0	(0x0a),a
	jp	GAME

; Copies 32 KB from GAME to the video memory: 128 columns of 256 rows, the
; port of column c and row r being 8000h + c * 256 + r.
show:	ld	hl,#GAME
	ld	b,#0x80
1$:	ld	c,#0
2$:	ld	a,(hl)
	out	(c),a
	inc	hl
	inc	c
	jr	nz,2$
	inc	b
	jr	nz,1$
	ret

; Reads HL sectors to GAME, from where the last read ended.
load:	ld	(left),hl
	ld	hl,#GAME
	ld	(dest),hl
next:	ld	hl,(left)
	ld	a,h
	or	l
	ret	z
	; The heads go to the cylinder first, if they are not there.
	ld	a,(at)
	ld	b,a
	ld	a,(cyl)
	cp	b
	call	nz,seek
	; n = the sectors left on this track, but no more than are wanted.
	ld	hl,(left)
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
	jr	nz,3$
	ld	a,c
	or	a
	jp	nz,fail
	jr	4$
3$:	cp	#0x40
	jp	nz,fail
	ld	a,c
	cp	#0x80
	jp	nz,fail
4$:	; The DMA channel must have moved every byte.
	in0	a,(0x30)
	bit	7,a
	jp	nz,fail

	; dest += n * 1024, left -= n, sector += n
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
	ld	a,(sector)
	add	a,c
	ld	(sector),a
	; At the end of the track: the other head, or the next cylinder.
	cp	#LAST + 1
	jp	nz,next
	ld	a,#FIRST
	ld	(sector),a
	ld	a,(head)
	xor	#1
	ld	(head),a
	jp	nz,next
	ld	a,(cyl)
	inc	a
	ld	(cyl),a
	jp	next

; Moves the heads to cylinder `cyl` and waits until they are there.
seek:	ld	a,#0x0f
	call	put
	xor	a
	call	put
	ld	a,(cyl)
	call	put
1$:	ld	a,#0x08		; Sense Interrupt Status
	call	put
	call	get
	cp	#0x80
	jr	z,1$		; no interrupt yet: a result of one byte
	ld	b,a
	call	get
	ld	c,a
	bit	5,b
	jr	z,1$
	; The seek must end normally, on the cylinder asked for.
	ld	a,b
	and	#0xc0
	jp	nz,fail
	ld	a,(cyl)
	cp	c
	jp	nz,fail
	ld	(at),a
	ret

fail:	; A sector that cannot be read: the computer stops.
	halt
	jr	fail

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
cyl:	.db	0		; the cylinder to read
at:	.db	0		; the cylinder where the heads are
head:	.db	0
sector:	.db	0
n:	.db	0
