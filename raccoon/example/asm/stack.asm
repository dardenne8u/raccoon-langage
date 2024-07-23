BITS 64
global _start

section .text
_start:
    push 60
    push 9
    mov rax, [rsp + 8]
    mov rbx, [rsp]
    add rax, rbx
    push rax

    mov rax, 1
    mov rdi, 1
    mov rsi, rsp
    mov rdx, 1
    syscall

    mov rax, 60
    mov rdi, 0
    syscall
