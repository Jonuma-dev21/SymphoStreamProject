```mermaid
sequenceDiagram
    participant UI as eframe UI
    participant AudioThread as CPAL Audio Thread
    participant Pipeline as AudioPipeline
    participant Source as SourceNode
    participant Speed as SpeedNode
    participant Filter as FilterNode
    participant Volume as VolumeNode
    participant Buffer as Visual Buffer

    %% ================= UI CONTROL =================
    UI->>UI: User clicks Play/Pause/Seek/Upload
    UI->>AudioThread: update Atomic states (play, seek, speed, volume, filter)

    %% ================= AUDIO LOOP =================
    loop Audio Callback (real-time)
        AudioThread->>Pipeline: next_sample()

        Pipeline->>Volume: next_sample()
        Volume->>Filter: next_sample()
        Filter->>Speed: next_sample()
        Speed->>Source: next_sample()

        Source->>Source: read sample + handle seek
        Source-->>Speed: sample

        Speed-->>Filter: transformed sample
        Filter-->>Volume: filtered sample
        Volume-->>Pipeline: final sample

        Pipeline-->>AudioThread: output sample
        AudioThread->>AudioDevice: write sample to speaker

        %% ================= VISUALIZATION =================
        AudioThread->>Buffer: push sample (or block avg)
    end

    %% ================= UI RENDER =================
    loop UI Frame (~60 FPS)
        UI->>Buffer: read samples
        Buffer-->>UI: waveform data
        UI->>UI: render Plot (egui_plot)
    end
```