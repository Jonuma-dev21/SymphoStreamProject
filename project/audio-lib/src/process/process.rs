use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::probe::Hint;
use symphonia::default;
use std::fs::File;
use hound;

pub fn decode_mp3(path: &str) -> Vec<f32> {
    let file = File::open(path).unwrap();
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &Default::default())
        .unwrap();

    let mut format = probed.format;

    let track = format.tracks().first().unwrap().clone();
    let mut decoder = default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .unwrap();

    let mut samples = Vec::new();

    while let Ok(packet) = format.next_packet() {
        let decoded = decoder.decode(&packet).unwrap();

        let mut buffer =
            SampleBuffer::<f32>::new(decoded.capacity() as u64, *decoded.spec());

        buffer.copy_interleaved_ref(decoded);

        samples.extend_from_slice(buffer.samples());
    }

    samples
}

pub fn encode_wav(samples: Vec<f32>) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create("/home/jonuma/Documents/Master1/S2/Cours/COA/symphostreamproject/project/ressources/nwel.wav", spec).unwrap();

    for s in samples {
        writer.write_sample(s).unwrap();
    }

    writer.finalize().unwrap();
}