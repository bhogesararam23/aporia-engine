; y[i] = sqrt(a[i] * b[i] + c[i]) / d[i]   for i in 0..n, in AVX2, written by hand.
;
; The computation is the shape of the inner step of a batched evaluator: four correctly-rounded IEEE
; operations (multiply, add, square root, divide) applied to a column of points. Each has one defined
; result in binary64, so any correct implementation, hand-written or compiled, must produce the same
; bits; the experiment checks that and then times them.
;
; System V AMD64 ABI:  rdi = y, rsi = a, rdx = b, rcx = c, r8 = d, r9 = n
; Unaligned loads and stores throughout (the callers pass slices, not aligned buffers). Four lanes per
; iteration, then a scalar tail. The multiply and the add are separate instructions on purpose: a fused
; multiply-add rounds once and would not be bit-identical to the model's evaluator, which rounds twice.

        default rel
        section .text
        global  aporia_experiment_kernel_avx2

aporia_experiment_kernel_avx2:
        xor     rax, rax
        mov     r10, r9
        and     r10, -4                 ; r10 = n rounded down to a multiple of 4
.vector:
        cmp     rax, r10
        jae     .tail
        vmovupd ymm0, [rsi + rax*8]
        vmulpd  ymm0, ymm0, [rdx + rax*8]
        vaddpd  ymm0, ymm0, [rcx + rax*8]
        vsqrtpd ymm0, ymm0
        vdivpd  ymm0, ymm0, [r8 + rax*8]
        vmovupd [rdi + rax*8], ymm0
        add     rax, 4
        jmp     .vector
.tail:
        cmp     rax, r9
        jae     .done
        vmovsd  xmm0, [rsi + rax*8]
        vmulsd  xmm0, xmm0, [rdx + rax*8]
        vaddsd  xmm0, xmm0, [rcx + rax*8]
        vsqrtsd xmm0, xmm0, xmm0
        vdivsd  xmm0, xmm0, [r8 + rax*8]
        vmovsd  [rdi + rax*8], xmm0
        inc     rax
        jmp     .tail
.done:
        vzeroupper
        ret

        section .note.GNU-stack noalloc noexec nowrite progbits
