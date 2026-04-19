use crate::pipeline::node::AudioNode;
use std::sync::{Arc};
use std::sync::atomic::{AtomicU32, Ordering};

pub struct SpeedNode {
    speed: Arc<AtomicU32>,
    input: Box<dyn AudioNode>,

    prev: f32,
    curr: f32,
    frac: f32,
}

impl SpeedNode {
    pub fn new(speed: f32, mut input: Box<dyn AudioNode>) -> Self {
        let prev = input.next_sample();
        let curr = input.next_sample();

        Self {
            speed: Arc::new(AtomicU32::new(speed.to_bits())),
            input,
            prev,
            curr,
            frac: 0.0,
        }
    }

    pub fn get_handle(&self) -> Arc<AtomicU32> {
        self.speed.clone()
    }
}

impl AudioNode for SpeedNode {
    fn next_sample(&mut self) -> f32 {
        let speed = f32::from_bits(self.speed.load(Ordering::Relaxed));

        // interpolation linéaire
        let out = self.prev + (self.curr - self.prev) * self.frac;

        self.frac += speed;

        while self.frac >= 1.0 {
            self.frac -= 1.0;
            self.prev = self.curr;
            self.curr = self.input.next_sample();
        }

        out
    }
}