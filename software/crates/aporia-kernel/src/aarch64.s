// Sums of products of intervals, rounded outward, for AArch64. The contract is that of x86_64.s.
//
//   x0 = acc   x1 = terms   x2 = count   x3 = n
//   v4, v5 = lo, lo and hi, hi of the term;  v16 = the sign bit of the lower half
//
// FPCR is put back as it was found.

    mrs     x8, fpcr
    bic     x9, x8, #0xC00000           // clear RMode, bits 22 and 23
    orr     x9, x9, #0x400000           // 0b01: round toward plus infinity
    msr     fpcr, x9
    isb

    mov     x10, #0x8000000000000000
    movi    v16.2d, #0
    mov     v16.d[0], x10

    cbz     x2, 5f
2:                                      // each term
    ldr     x11, [x1], #8
    ld1r    {v4.2d}, [x1], #8
    ld1r    {v5.2d}, [x1], #8
    mov     x12, x0
    mov     x13, x3
    cbz     x13, 4f
3:                                      // each interval
    ldr     q0, [x11], #16
    fmul    v1.2d, v0.2d, v5.2d         //  s.lo * hi,  s.hi * hi
    fneg    v2.2d, v0.2d
    fmul    v0.2d, v0.2d, v4.2d         //  s.lo * lo,  s.hi * lo
    fmul    v3.2d, v2.2d, v5.2d         // -s.lo * hi, -s.hi * hi
    fmul    v2.2d, v2.2d, v4.2d         // -s.lo * lo, -s.hi * lo
    fmax    v0.2d, v0.2d, v1.2d         // candidates for the upper end
    fmax    v2.2d, v2.2d, v3.2d         // candidates for minus the lower end
    zip1    v1.2d, v2.2d, v0.2d
    zip2    v3.2d, v2.2d, v0.2d
    fmax    v1.2d, v1.2d, v3.2d         // (-lo, hi) of the product
    ldr     q0, [x12]
    eor     v0.16b, v0.16b, v16.16b
    fadd    v0.2d, v0.2d, v1.2d
    eor     v0.16b, v0.16b, v16.16b
    str     q0, [x12], #16
    subs    x13, x13, #1
    b.ne    3b
4:
    subs    x2, x2, #1
    b.ne    2b
5:
    msr     fpcr, x8
    isb
