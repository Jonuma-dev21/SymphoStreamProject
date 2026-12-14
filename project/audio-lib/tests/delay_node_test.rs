use audio_lib::pipeline::node::{AudioNode, AudioPipeline};
use audio_lib::units::delay::DelayNode;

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
fn delay_outputs_input_after_configured_number_of_samples() {
    let node = DelayNode::new(2, 0.0, Box::new(FixedSource::new(vec![1.0, 2.0, 3.0, 4.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    for expected in [1.0, 2.0, 3.0, 4.0] { close(pipeline.next_sample(), expected); }
}

#[test]
fn feedback_repeats_delayed_signal() {
    let node = DelayNode::new(1, 0.5, Box::new(FixedSource::new(vec![1.0, 0.0, 0.0, 0.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    for expected in [1.0, 0.5, 0.25, 0.125] { close(pipeline.next_sample(), expected); }
}

#[test]
fn zero_delay_size_is_safely_normalized_to_one_sample() {
    let node = DelayNode::new(0, 0.0, Box::new(FixedSource::new(vec![0.75, -0.25])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    close(pipeline.next_sample(), 0.75);
    close(pipeline.next_sample(), -0.25);
}
