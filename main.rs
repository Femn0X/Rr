use std::sync::atomic::{AtomicI64, Ordering};

static NEXT_ID: AtomicI64 = AtomicI64::new(1);

struct Any<T> {
    val: T,
}

impl<T> Any<T> {
    fn new(v: T) -> Self {
        Self { val: v }
    }

    fn get(self) -> T {
        self.val
    }
}

struct SBox<T> {
    val: T,
    id: i64,
}

impl<T> SBox<T> {
    fn new(v: T) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

        Self { val: v, id }
    }

    fn id(&self) -> i64 {
        self.id
    }

    fn get(&self) -> &T {
        &self.val
    }
}

fn main() {
    let a: Any<i64> = Any::new(12);
    let b: SBox<f64> = SBox::new(3.57);

    println!("{}", a.get());
    println!("ID: {}", b.id());
    println!("Value: {}", b.get());
}
