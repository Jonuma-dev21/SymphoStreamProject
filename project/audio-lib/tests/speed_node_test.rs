use audio_lib::pipeline::node::{AudioNode, AudioPipeline};
use audio_lib::units::speed::SpeedNode;
use std::sync::atomic::Ordering;

struct FixedSource { samples: Vec<f32>, index: usize }
impl FixedSource {
    fn new(samples: Vec<f32>) -> Self { Self { samples, index: 0 } }
}
impl AudioNode for FixedSource {
    fn next_sample(&mut self) -> f32 {
        let value = self.samples.get(self.index).copied().unwrap_or(0.0);
        self.index += 1;
        value
    }
}
fn close(a: f32, b: f32) { assert!((a - b).abs() < 1e-6, "{a} != {b}"); }

#[test]
fn speed_one_reads_samples_sequentially() {
    let node = SpeedNode::new(1.0, Box::new(FixedSource::new(vec![0.0, 1.0, 2.0, 3.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    for expected in [0.0, 1.0, 2.0, 3.0] { close(pipeline.next_sample(), expected); }
}

#[test]
fn speed_two_skips_every_other_sample() {
    let node = SpeedNode::new(2.0, Box::new(FixedSource::new(vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    for expected in [0.0, 2.0, 4.0] { close(pipeline.next_sample(), expected); }
}

#[test]
fn speed_handle_updates_playback_rate() {
    let node = SpeedNode::new(1.0, Box::new(FixedSource::new(vec![0.0, 1.0, 2.0, 3.0, 4.0])));
    let handle = node.get_handle();
    let mut pipeline = AudioPipeline::new(Box::new(node));
    close(pipeline.next_sample(), 0.0);
    handle.store(2.0_f32.to_bits(), Ordering::Relaxed);
    close(pipeline.next_sample(), 2.0);
}
