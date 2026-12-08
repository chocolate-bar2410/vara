--!strict
local fs = require("@vara/fs")
local media = require("@vara/media")

local audioA = media.Audio("demo_scripts/audio/Pink_noise.ogg")

audioA:Saturate(12,"ARCTAN")
          :Notch(500)
          :Trim(0,5)
          :Lowpass(3000)
          :FadeIn(2)
          :FadeOut(2)

fs.File("demo_scripts/audio/Pink_noise_filtered.flac"):Write(audioA:Encode("FLAC"))