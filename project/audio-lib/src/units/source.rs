use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::pipeline::node::AudioNode;

pub struct SourceNode {
    samples: Arc<Vec<f32>>,
    index: f32,
    seek: Arc<AtomicU32>, 
}

impl SourceNode {
    pub fn new(samples: Arc<Vec<f32>>) -> Self {
        Self {
            samples,
            index: 0.0,
            seek: Arc::new(AtomicU32::new(0)),
        }
    }

    
    pub fn get_seek_handle(&self) -> Arc<AtomicU32> {
        self.seek.clone()
    }
}
impl AudioNode for SourceNode {
    fn next_sample(&mut self) -> f32 {
        let target_pos = self.seek.swap(u32::MAX, Ordering::Relaxed);

        if target_pos != u32::MAX {
           
            self.index = target_pos as f32;

            if self.index >= self.samples.len() as f32 {
                self.index = (self.samples.len() as f32 - 1.0).max(0.0);
            }
        }

        let i = self.index as usize;
        let value = if i < self.samples.len() {
            self.samples[i]
        } else {
            0.0
        };

        if i < self.samples.len() {
            self.index += 1.0;
        }

        value
    }
}