use std::{io,fs};

fn linux_head()->String{
    "section .text\nglobal _start\n".to_string()
}

fn push_stack(s:usize)->String{
    format!("    push rbp\n    mov rbp,rsp\n    sub rsp,{s}\n")
}

fn pop_stack()->String{
    "    mov rsp,rbp\n    pop rbp\n".to_string()
}

fn linux_end(rv:i8)->String{
    format!("    mov rax,60\n    mov rdi,{rv}\n    syscall\n")
}

fn get_stack_pos(index:usize)->usize{
    (index+1)*8
}

fn store(i:usize,v:&Vec<isize>)->String{
    format!("    mov qword [rbp-{}],{}\n",get_stack_pos(i),v[i])
}

fn add(b:usize)->String{
    format!("    add rax,[rbp-{}]\n",get_stack_pos(b))
}

fn define_buf()->String{
"\
section .bss
    buf resb 32
".to_string()
}

fn define_print()->String{
"\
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
".to_string()
}

fn start()->String{
    "_start:\n".to_string()
}

fn main(){
    let mut buf="".to_string();
    io::stdin().read_line(&mut buf).unwrap();
    let args:Vec<isize>=buf.split_whitespace().map(|x|{x.parse::<isize>().unwrap()}).collect();
    let mut res="".to_string();
    let stack_size=args.len()*8+20;
    res+=&define_buf();
    res+=&linux_head();
    res+=&define_print();
    res+=&start();
    res+=&push_stack(stack_size);
    let mut i=0;
    while i<args.len(){
        res+=&store(i,&args);
        i+=1;
    }

    res+="    mov rax,0\n";

    i=0;
    while i<args.len(){
        res+=&add(i);
        i+=1;
    }

    res+="    call print\n";

    res+=&pop_stack();
    res+=&linux_end(0);
    fs::write("a.asm",res).expect("ass");
}
