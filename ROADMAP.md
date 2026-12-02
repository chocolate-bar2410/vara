## todo

### v0.4.0
- [x] configuration
    - [x] .toml config file
    - [x] directories
    - [x] permissions
- [x] standard library
    - [x] FFI
        - [x] suffix
        - [x] DLL loading
        - [x] calling from C ABI
            - [x] function definitions
    - [ ] media
        - [ ] audio
            - [x] larger decoding support (.mp3, .m4a)
            - [x] .ogg vorbis encoding
            - [x] mono -> stereo
            - [ ] convolution

        - [ ] spectrum
            - [ ] FFT
            - [ ] convolution

            - [ ] time stretch
            - [ ] pitch shifting(phase vocoder)
            
            - [ ] formants
            - [ ] LPC
            - [ ] spectral envelope

### v0.5.0
- [ ] standard library
    - [ ] networking
        - [ ] websockets
        - [ ] UDP
    - [ ] system
        - [ ] gpu
            - [ ] gpu picking
            - [ ] compute shaders