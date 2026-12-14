use audio_lib::AudioBuffer;

#[test]
fn new_buffer_preserves_metadata_and_samples() {
    let buffer = AudioBuffer::new(vec![0.25, -0.5, 1.0], 48_000, 2);
    assert_eq!(buffer.samples, vec![0.25, -0.5, 1.0]);
    assert_eq!(buffer.sample_rate, 48_000);
    assert_eq!(buffer.channels, 2);
    assert_eq!(buffer.len(), 3);
    assert!(!buffer.is_empty());
}

#[test]
fn empty_buffer_has_no_samples() {
    let buffer = AudioBuffer::empty();
    assert!(buffer.is_empty());
    assert_eq!(buffer.len(), 0);
    assert_eq!(buffer.sample_rate, 0);
    assert_eq!(buffer.channels, 0);
}

#[test]
fn map_and_scale_transform_samples_without_changing_metadata() {
    let buffer = AudioBuffer::new(vec![1.0, -2.0, 0.5], 44_100, 1);
    let doubled = buffer.map(|sample| sample * 2.0);
    assert_eq!(doubled.samples, vec![2.0, -4.0, 1.0]);
    assert_eq!(doubled.sample_rate, 44_100);
    assert_eq!(doubled.channels, 1);

    let scaled = buffer.scale(0.5);
    assert_eq!(scaled.samples, vec![0.5, -1.0, 0.25]);
    assert_eq!(buffer.samples, vec![1.0, -2.0, 0.5]);
}
