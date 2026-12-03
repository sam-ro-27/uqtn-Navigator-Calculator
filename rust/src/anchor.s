# Assembly anchor lock — for bare-metal port
# x86_64 System V: returns -3.14 + 3.14 in xmm0
    .text
    .globl anchor_lock
anchor_lock:
    movsd .LCneg(%rip), %xmm0
    addsd .LCpos(%rip), %xmm0
    ret
    .section .rodata
.LCneg: .double -3.14
.LCpos: .double 3.14
