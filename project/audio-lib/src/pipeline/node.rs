use crate::audio::AudioBuffer;
use crate::units::DelayNode;
use crate::units::FilterNode;
use crate::units::VolumeNode;
use crate::units::SpeedNode;
use std::sync::{Arc, atomic::{AtomicU32, Ordering}};

pub trait AudioNode {
    fn process_sample(&mut self, input: f32) -> f32;
}

pub struct AudioPipeline {
    volume: VolumeNode,
    filter: FilterNode,
    delay: DelayNode,
    speed: SpeedNode,
}

impl AudioPipeline {
    pub fn new() -> Self {
        Self {
            volume: VolumeNode::new(1.0),
            filter: FilterNode::new(0.05),
            delay: DelayNode::new(4410, 0.5),
            speed: SpeedNode::new(1.0),
        }
    }

    pub fn add_volume_node(&mut self, node: VolumeNode) {
        self.volume = node;
    }

    pub fn add_filter_node(&mut self, node: FilterNode) {
        self.filter = node;
    }

    pub fn add_delay_node(&mut self, node: DelayNode) {
        self.delay = node;
    }

    pub fn add_speed_node(&mut self, node: SpeedNode) {
        self.speed = node;
    }


     pub fn set_volume(&self, gain: f32) {
        self.volume.set_gain(gain);
    }

    pub fn get_volume_handle(&self) -> Arc<AtomicU32> {
        self.volume.get_shared()
    }

    pub fn process_sample(&mut self, mut s: f32) -> f32 {
        s = self.speed.process_sample(s);
        s = self.filter.process_sample(s);
        s = self.delay.process_sample(s);
        s = self.volume.process_sample(s);
        s
    }
}