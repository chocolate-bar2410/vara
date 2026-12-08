---
icon: octicons/triangle-16
---

<h1 class = "API-header" markdown> 
<span class="API-icon" markdown>:octicons-triangle-24:</span> 
media
</h1>

Vara's library for processing media files.

```luau
const media = require("@vara/media")
const fs = require("@vara/fs")

local image: Image = media.Image("./demo_scripts/images/basn2c16.png")

fs.Write("./demo_scripts/images/basn2c16.qoi",image:Encode("QOI"))

```

---

## functions

<h3 markdown>Image<span class="API-type"> -> Image </span></h3>
```luau
media.Image(
    data : buffer | string | File
) : Image
```
Creates a image from a File, pathstring or a raw buffer.  
Creating a image from a raw buffer assumes the image is RGBA.

Raw buffers are assumed to contain 32 bit float RGBA values.

supported file formats:

* PNG
* JPEG
* WEBP
* PNM
* BMP
* QOI
* TIFF
* HDR
* EXR

<h3 markdown>Audio<span class="API-type"> -> Audio </span></h3>
```luau
media.Audio(
    data : AudioConfigTable | string | File
) : Audio
```
Creates a audio from a File, pathstring or an audio config table.

|format | codec                     | encode               | decode              |
|-------|---------------------------|:--------------------:|:-------------------:|
|.wav   | PCM, ADPCM                | :octicons-check-16:  | :octicons-check-16: |
|.flac  | FLAC                      | :octicons-check-16:  | :octicons-check-16: |
|.ogg   | Vorbis, FLAC              | Vorbis only          | :octicons-check-16: |
|.mkv   | PCM, Vorbis, ADPCM, FLAC  | :octicons-x-16:      | :octicons-check-16: |
|.webm  | Vorbis, PCM               | :octicons-x-16:      | :octicons-check-16: |
|.aiff  | AIFF                      | :octicons-x-16:      | :octicons-check-16: |
|.mp3   | MP3                       | :octicons-x-16:      | :octicons-check-16: |
|.aac   | AAC                       | :octicons-x-16:      | :octicons-check-16: |
|.m4a   | AAC                       | :octicons-x-16:      | :octicons-check-16: |
|.mp4   | AAC, MP3                  | :octicons-x-16:      | :octicons-check-16: |


<h3 markdown>AudioConfigTable</h3>

```luau
type AudioConfigTable = {
    -- tracks containing a 32bit float buffer per channel.
    Tracks: {buffer},
    -- the sample rate in hz.
    SampleRate: number,
    -- the ammount of frames.
    Frames: number,
}
```