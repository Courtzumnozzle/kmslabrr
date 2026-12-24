struct CoreBuffer {
    state: i64,
}

impl CoreBuffer {
    fn new(seed: i64) -> Self {
        CoreBuffer { state: seed }
    }

    fn decode_context(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 77) % 997;
        }
        count
    }
}

fn main() {
    let obj = CoreBuffer::new(77);
    println!("{}", obj.decode_context(77));
}
