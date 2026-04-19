use std::sync::{Arc};
use std::sync::atomic::AtomicU32;

pub trait AudioNode: Send {
    fn next_sample(&mut self) -> f32;
}

pub struct AudioPipeline {
    root: Box<dyn AudioNode>,
    volume_handle: Arc<AtomicU32>,
    speed_handle: Arc<AtomicU32>,
}

impl AudioPipeline {
    pub fn new(
        root: Box<dyn AudioNode>,
        volume_handle: Arc<AtomicU32>,
        speed_handle: Arc<AtomicU32>,
    ) -> Self {
        Self {
            root,
            volume_handle,
            speed_handle,
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        self.root.next_sample()
    }

    pub fn volume_handle(&self) -> Arc<AtomicU32> {
        self.volume_handle.clone()
    }

    pub fn speed_handle(&self) -> Arc<AtomicU32> {
        self.speed_handle.clone()
    }
}