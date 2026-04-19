classDiagram

class AudioEngine {
    - pipeline: AudioPipeline
    + run()
}

class AudioPipeline {
    - root: Box~dyn AudioNode~
    + next_sample() f32
}

class AudioNode {
    <<trait>>
    + next_sample() f32
}

class SourceNode {
    - samples: Arc~Vec~f32~~
    - index: f32
    - seek: Arc~AtomicI64~
    + get_seek_handle() Arc~AtomicI64~
    + next_sample() f32
}

class SpeedNode {
    - speed: Arc~AtomicU32~
    - input: Box~dyn AudioNode~
    + get_handle() Arc~AtomicU32~
    + next_sample() f32
}

class VolumeNode {
    - gain: Arc~AtomicU32~
    - input: Box~dyn AudioNode~
    + get_handle() Arc~AtomicU32~
    + next_sample() f32
}

class FilterNode {
    - cutoff: f32
    - prev: f32
    - input: Box~dyn AudioNode~
    + next_sample() f32
}

class DelayNode {
    - buffer: Vec~f32~
    - index: usize
    - feedback: f32
    - input: Box~dyn AudioNode~
    + next_sample() f32
}

AudioEngine --> AudioPipeline
AudioPipeline --> AudioNode : root

AudioNode <|.. SourceNode
AudioNode <|.. SpeedNode
AudioNode <|.. VolumeNode
AudioNode <|.. FilterNode
AudioNode <|.. DelayNode

SpeedNode --> AudioNode : input
VolumeNode --> AudioNode : input
FilterNode --> AudioNode : input
DelayNode --> AudioNode : input