use audio_lib::pipeline::node::{AudioNode, AudioPipeline};
use audio_lib::units::filter::FilterNode;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

struct FixedSource {
    samples: Vec<f32>,
    index: usize,
}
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
fn low_pass_filter_moves_towards_input() {
    let node = FilterNode::new(0.5, Box::new(FixedSource::new(vec![1.0, 1.0, 0.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    close(pipeline.next_sample(), 0.5);
    close(pipeline.next_sample(), 0.75);
    close(pipeline.next_sample(), 0.375);
}

#[test]
fn filter_parameter_can_be_changed_through_handle() {
    let node = FilterNode::new(0.25, Box::new(FixedSource::new(vec![1.0, 1.0])));
    let handle = node.get_handle();
    let mut pipeline = AudioPipeline::new(Box::new(node));
    close(pipeline.next_sample(), 0.25);
    handle.store(1.0_f32.to_bits(), Ordering::Relaxed);
    close(pipeline.next_sample(), 1.0);
}

#[test]
fn filter_with_zero_cutoff_keeps_initial_state() {
    let node = FilterNode::new(0.0, Box::new(FixedSource::new(vec![1.0, -1.0])));
    let mut pipeline = AudioPipeline::new(Box::new(node));
    close(pipeline.next_sample(), 0.0);
    close(pipeline.next_sample(), 0.0);
}
