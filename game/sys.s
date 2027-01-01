; SPDX-License-Identifier: Apache-2.0
;
; The keyboard. It sends a code on ASCI channel 1 when a key goes down, and
; again while the key is held. The boot ROM has set the channel up.

	.module sys
	.hd64

	.globl	_kbd_poll, _key

STAT1 = 0x05
RDR1 = 0x09
CNTLA1 = 0x01
; The bit of CNTLA1 that clears the errors when it is written as 0.
EFR = 3

	.area	_DATA
_key:	.ds	1

	.area	_CODE
; Puts the code of a key into _key, or 0 when no key came. A code with a
; parity or framing error is dropped.
_kbd_poll:
	in0	a,(STAT1)
	ld	b,a
	xor	a
	bit	7,b
	jr	z,1$
	in0	a,(RDR1)
1$:	ld	(_key),a
	ld	a,b
	and	#0x70
	ret	z
	; An overrun, a parity or a framing error: clear it, and drop the code
	; unless only an overrun came, which loses an earlier one.
	in0	a,(CNTLA1)
	res	EFR,a
	out0	(CNTLA1),a
	ld	a,b
	and	#0x30
	ret	z
	xor	a
	ld	(_key),a
	ret
