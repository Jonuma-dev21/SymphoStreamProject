```mermaid
classDiagram

class AudioEngine {
    - pipeline: AudioPipeline
    - is_playing: Arc~AtomicBool~
    - visual_buffer: Arc~Mutex~Vec~f32~~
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
    - samples: Arc~Mutex~Vec~f32~
    - index: f32
    - seek: Arc~AtomicU32~
    + get_seek_handle() Arc~AtomicU32~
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
    - cutoff: Arc~AtomicU32~
    - prev: f32
    - input: Box~dyn AudioNode~
    + get_handle() Arc~AtomicU32~
    + next_sample() f32
}

class DelayNode {
    - buffer: Vec~f32~
    - index: usize
    - feedback: f32
    - input: Box~dyn AudioNode~
    + next_sample() f32
}

class AudioApp {
    - play_handle: Arc~AtomicBool~
    - speed_handle: Arc~AtomicU32~
    - volume_handle: Arc~AtomicU32~
    - filter_handle: Arc~AtomicU32~
    - seek_handle: Arc~AtomicI64~
    - visual_buffer: Arc~Mutex~Vec~f32~~
    + update()
}

class CPALStream {
    + build_output_stream()
    + play()
}

%% ===================== RELATIONS =====================

AudioEngine --> AudioPipeline
AudioEngine --> CPALStream
AudioEngine --> AudioApp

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

AudioApp --> AudioEngine : controls
AudioApp --> AudioNode : updates Atomic values
AudioEngine --> AudioApp : visual_buffer sync

```