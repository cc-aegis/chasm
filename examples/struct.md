# Cerium
```rust
struct Vec2 {
    x: f16,
    y: f16,
}

fn mirror(vec: &Vec2) {
    std::mem::swap(&vec.x, &vec.y)
}

fn main() {
    let c = center();
    mirror(&c);
}

fn center() -> Vec2 {
    Vec2 {
        0.0,
        0.0,
    }
}
```

# Chasm
```
#[mirror(&Vec2)]
mirror vec[1] {
    param p1[1] {
        mov p1 vec
        param p2[1] {
            mov p2 vec
            add p2 #1
            call std::mem::swap 
        }
    }
}

#[main]
main() {
    alloc c[2] {
        call c center
        
    }
}
```