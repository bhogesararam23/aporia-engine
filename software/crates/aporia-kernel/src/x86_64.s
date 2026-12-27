# Sums of products of intervals, rounded outward, for x86-64 with SSE2, which every such processor has.
#
#   void aporia_products(double *acc, const struct term *terms, size_t count, size_t n)
#   struct term { const double *s; double lo, hi; }
#
# acc is n intervals (lo, hi). For each term, acc[j] += s[j] * [lo, hi] for j in 0..n.
#
# There is one rounding mode for two directions, so an interval is held as (-lo, hi): both are rounded up,
# and minus a number that was rounded up is the number rounded down. The upper end of a product is the
# largest of four products, and minus its lower end is the largest of the same four with the other sign.
#
#   rdi = acc   rsi = terms   rdx = count   rcx = n
#   xmm4, xmm5 = lo, lo and hi, hi of the term;  xmm6, xmm7 = the same with the other sign
#   xmm8 = the sign bit of the lower half
#
# System V order of arguments. The caller names every register that is used here. MXCSR is put back as it
# was found, and its sticky exception flags stay as the calculation left them.

    sub     rsp, 16
    stmxcsr dword ptr [rsp]
    mov     eax, dword ptr [rsp]
    and     eax, -24577                 # 0xffff9fff: clear bits 13 and 14
    or      eax, 16384                  # 0x4000: round toward plus infinity
    mov     dword ptr [rsp + 4], eax
    ldmxcsr dword ptr [rsp + 4]

    mov     eax, 1
    movd    xmm8, eax
    psllq   xmm8, 63                    # (-0.0, +0.0)

    test    rdx, rdx
    jz      5f
2:                                      # each term
    mov     r8, qword ptr [rsi]
    movsd   xmm4, qword ptr [rsi + 8]
    movsd   xmm5, qword ptr [rsi + 16]
    unpcklpd xmm4, xmm4
    unpcklpd xmm5, xmm5
    pcmpeqd xmm9, xmm9
    psllq   xmm9, 63                    # (-0.0, -0.0)
    movapd  xmm6, xmm4
    xorpd   xmm6, xmm9
    movapd  xmm7, xmm5
    xorpd   xmm7, xmm9
    xor     r9d, r9d
    test    rcx, rcx
    jz      4f
3:                                      # each interval
    movupd  xmm0, xmmword ptr [r8 + r9]
    movapd  xmm1, xmm0
    movapd  xmm2, xmm0
    movapd  xmm3, xmm0
    mulpd   xmm0, xmm4                  #  s.lo * lo,  s.hi * lo
    mulpd   xmm1, xmm5                  #  s.lo * hi,  s.hi * hi
    mulpd   xmm2, xmm6                  # -s.lo * lo, -s.hi * lo
    mulpd   xmm3, xmm7                  # -s.lo * hi, -s.hi * hi
    maxpd   xmm0, xmm1                  # candidates for the upper end
    maxpd   xmm2, xmm3                  # candidates for minus the lower end
    movapd  xmm1, xmm2
    unpcklpd xmm1, xmm0
    unpckhpd xmm2, xmm0
    maxpd   xmm1, xmm2                  # (-lo, hi) of the product
    movupd  xmm0, xmmword ptr [rdi + r9]
    xorpd   xmm0, xmm8
    addpd   xmm0, xmm1
    xorpd   xmm0, xmm8
    movupd  xmmword ptr [rdi + r9], xmm0
    add     r9, 16
    dec     rcx
    jnz     3b
    mov     rcx, r9
    shr     rcx, 4
4:
    add     rsi, 24
    dec     rdx
    jnz     2b
5:
    ldmxcsr dword ptr [rsp]
    add     rsp, 16
