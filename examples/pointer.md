# Cerium
```rust
fn inc_ptr(ptr: &i16) {
    *ptr = *ptr + 1;
}

fn main() {
    let x = 0;
    inc_ptr(&x);
}
```

# Chasm
```
#inc_ptr(&i16)
inc_ptr ptr[1] {
    alloc _0[1] {
        read _0 ptr
        add _0 #1
        write ptr _0
    }
    ret
}

#main()
main {
    alloc x[1] {
        mov x #0
        param p0 {
            ref p0 x
            call inc_ptr
        }
    }
}
```

# Amine
```
inc_ptr(&i16):
    read r0 [#-3]
    inc r0
    write [#-3] r0
    ret

main():
    push #0
    push rb
    ; add [#1] #0
    call inc_ptr(&i16)
    ret
```