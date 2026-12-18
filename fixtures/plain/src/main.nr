// Plain Noir fixture: exercises the grammar and `nargo lsp` without Aztec.
global MAX: u32 = 10;

trait Shape {
    fn area(self) -> Field;
}

trait Area = Shape;

struct Rect {
    w: Field,
    h: Field,
}

impl Shape for Rect {
    fn area(self) -> Field {
        self.w * self.h
    }
}

unconstrained fn helper() -> u128 {
    5u128
}

fn main(x: Field, y: pub Field) {
    let mut total: u32 = 0;
    for i in 0..MAX {
        total += i;
    }
    // Safety: test fixture, the result is checked right below.
    let big = unsafe { helper() };
    assert(big == 5, "helper changed");
    assert_eq(x, y);
    let message = f"total is {total}";
    let _ = message;
    let r = Rect { w: x, h: y };
    let _ = r.area();
    comptime {
        let _ = 1;
    }
}

#[test]
fn test_main() {
    main(1, 1);
}
