use std::sync::{Arc};
use std::sync::atomic::AtomicU32;

pub trait AudioNode: Send {
    fn next_sample(&mut self) -> f32;
}

pub struct AudioPipeline {
    root: Box<dyn AudioNode>
}

impl AudioPipeline {
    pub fn new(
        root: Box<dyn AudioNode>
    ) -> Self {
        Self {
            root
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        self.root.next_sample()
    }


}