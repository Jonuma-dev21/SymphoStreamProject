use crate::audio::AudioBuffer;
use crate::units::DelayNode;
use crate::units::FilterNode;
use crate::units::VolumeNode;
use crate::units::SpeedNode;

pub trait AudioNode {
    fn process(&mut self,input: AudioBuffer) -> AudioBuffer;
}

pub struct AudioPipeline {
    volume: VolumeNode,
    filter: FilterNode,
    delay: DelayNode,
    speed: SpeedNode,

}

impl AudioPipeline {
    pub fn new() -> Self {
        Self { volume: VolumeNode::new(1.0), filter: FilterNode::new(0.0), delay: DelayNode::new(0.0), speed: SpeedNode::new(1.0)}
    }

    pub fn add_volume_node(&mut self, volume: VolumeNode) {
        self.volume = volume;
    }

    pub fn add_filter_node(&mut self, filter: FilterNode) {
        self.filter = filter;
    }

    pub fn add_delay_node(&mut self, delay: DelayNode) {
        self.delay = delay;
    }

    pub fn add_speed_node(&mut self, speed: SpeedNode) {
        self.speed = speed;
    }
    pub fn process(&mut self, input: AudioBuffer) -> AudioBuffer {
        let mut buffer = input.clone();
        buffer = self.volume.process(buffer);
        buffer = self.filter.process(buffer);
        buffer = self.delay.process(buffer);
        buffer = self.speed.process(buffer);
        buffer
    }
}