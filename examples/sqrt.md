# Cerium Implementation
```rust
fn sqrt(radicand: f16) -> f16 {
    let approx = (((radicand alias u16) >> 1) + 0x1E00) alias f16 in
        ((1.0 / approx) + approx) * 0.5
}
```

# Chasm
```
#[sqrt(f16)->f16]
sqrt radicand[1] {
    alloc approx[1] {
        mov approx radicand
        shr approx #1
        add approx #0x1E00
        result res[1] {
            mov res #1.0
            fdiv res approx
            fadd res approx
            fmul res #0.5
            ret
        }
    }
}
```

Notes:
- approx does not collide with radicand (but overlap)

Vars (Stack Size = 0):
- radicand: [#-3]
- approx: [#-3]
- res: r0

# Amine
```
sqrt(f16)->f16:
    sshr [#-3]
    add [#-3] #0x1E00
    mov r0 #1.0
    fdiv r0 [#-3]
    fadd r0 [#-3]
    fmul #0.5
    ret
```

# Evaluation
Statistic   | Compiler
----------- | --------
Word Count  |       14
Instrucions |        7