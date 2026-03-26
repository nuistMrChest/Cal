section .bss
    buf resb 32
section .text
global _start
print:
    lea rsi,[rel buf+31]
    mov rbx,10
    cmp rax,0
    jne .loop
    mov byte [rsi],'0'
    mov rdx,1
    jmp .write
.loop:
    xor rdx,rdx
    div rbx
    add dl,'0'
    mov [rsi],dl
    dec rsi
    test rax,rax
    jne .loop
    inc rsi
    lea rdx,[rel buf+32]
    sub rdx,rsi
.write:
    mov rax,1
    mov rdi,1
    syscall 
    ret
_start:
    push rbp
    mov rbp,rsp
    sub rsp,36
    mov qword [rbp-8],34
    mov qword [rbp-16],35
    mov rax,0
    add rax,[rbp-8]
    add rax,[rbp-16]
    call print
    mov rsp,rbp
    pop rbp
    mov rax,60
    mov rdi,0
    syscall
