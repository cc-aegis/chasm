# Cerium Implementation
```rust
const random::SEED: u16 = 0xACE1;

fn random::next<T>() -> T {
    let seed = *random::SEED;
    let is_uneven = (seed & 1) alias bool;
    seed = seed >> 1;
    if is_uneven {
        seed = seed ^ 0xB400;
    }
    (*random::SEED = seed) alias T
}
```

# Chasm
```
random::SEED {
    dw #0xACE1
}

#[random::next<T>()->T]
random::next() {
    alloc seed {
        read seed random::SEED
        alloc is_uneven {
            mov is_uneven seed
            and is_uneven #1
            shr seed #1
            jrz is_uneven .skip
            xor seed #0xB400
        .skip:
            write random::SEED seed
            result res {
                mov res seed
                ret
            }
        }
    }
}
```

Notes:
- seed does not collide with res (but overlap)
- no function call during lifetime of seed

Vars (Stack Size = 1):
- seed: r0
- is_uneven: r1
- res: r0

# Amine
```
random::next<T>()->T:
    push r1
    read r0 random::SEED
    mov r1 r0
    and r1 #1
    sshr r0
    jrz r1 .skip
    xor r0 #0xB400
.skip:
    write random::SEED r0
    pop r1
    ret
```

# Human Result
```
randrom::next<T>()->T:
    read r0 rand::SEED
    push r0
    and [#0] #1
    sshr r0
    jrz [#0] .end
    xor r0 0xB400
.end:
    dec rs
    write rand::SEED r0
    ret
```

# Comparison Compiler vs Human
Statistic   | Compiler | Human
----------- | -------- | -----
Word Count  |       15 |    16
Instrucions |       10 |     9