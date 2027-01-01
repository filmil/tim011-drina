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
; Channel 1 on, 8 bits with parity, and EFR clear, which clears the errors.
CNTLA1_VALUE = 0x76

	.area	_DATA
_key:	.ds	1

	.area	_CODE
; Puts the code of a key into _key, or 0 when no key came.
_kbd_poll:
	in0	a,(STAT1)
	ld	b,a
	and	#0x70
	jr	z,1$
	; An overrun, a parity or a framing error: clear it.
	ld	a,#CNTLA1_VALUE
	out0	(CNTLA1),a
1$:	xor	a
	bit	7,b
	jr	z,2$
	in0	a,(RDR1)
2$:	ld	(_key),a
	ret
