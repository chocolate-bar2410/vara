--!strict
local fs = require("@vara/fs")
local media = require("@vara/media")

local drum_file = fs.File("demo_scripts/audio/x00y00.wav")
local drum_audio = media.Audio(drum_file)
:MonoToStereo()
:Saturate(2,"ARCTAN")
:Compress({
    Input     = 4,
    Output    = 1,
    Threshold = -10,
    Ratio     = 2,
    Attack    = 0.14,
    Release   = 0.1,
    Knee      = 0
})
:Highpass(500)
:Amplify(2)
fs.File("demo_scripts/audio/x00y00_stereo.wav"):Write(drum_audio:Encode("WAV"))