use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::pipeline::node::AudioNode;

pub struct SourceNode {
    samples: Arc<Vec<f32>>,
    index: f32,
    seek: Arc<AtomicI64>, 
}

impl SourceNode {
    pub fn new(samples: Arc<Vec<f32>>) -> Self {
        Self {
            samples,
            index: 0.0,
            seek: Arc::new(AtomicI64::new(0)),
        }
    }

    
    pub fn get_seek_handle(&self) -> Arc<AtomicI64> {
        self.seek.clone()
    }
}

impl AudioNode for SourceNode {
    fn next_sample(&mut self) -> f32 {
       
        let shift = self.seek.swap(0, Ordering::Relaxed);

        if shift != 0 {
            self.index += shift as f32;

            if self.index < 0.0 {
                self.index = 0.0;
            }

            if self.index >= self.samples.len() as f32 {
                self.index = self.samples.len() as f32 - 1.0;
            }
        }

        let i = self.index as usize;

        let value = if i < self.samples.len() {
            self.samples[i]
        } else {
            0.0
        };

        self.index += 1.0;

        value
    }
}