use audio_lib::AudioBuffer;

fn main() {
    let buffer = AudioBuffer::new(vec![0.5, 1.0, -0.5]);

    let louder = buffer.scale(2.0);

    println!("{:?}", louder.samples);
}