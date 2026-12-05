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
        - [x] strings 
    - [x] media
        - [x] audio
            - [x] larger decoding support (.mp3, .m4a)
            - [x] .ogg vorbis encoding
            - [x] mono -> stereo
    - [x] IO
        - [x] read async io with timeout
- [ ] CLI
    - [ ] scaffolds
        - [x] console project
        - [x] library project
        - [ ] cli project
        - [ ] desktop app project
    - [ ] better theming

### v0.5.0
- [ ] standard library
    - [ ] Application builder
        - [ ] logging
        - [ ] diagnostics
        - [ ] lifecycle
    - [ ] networking
        - [ ] websockets
        - [ ] UDP
    - [ ] official extension importing
        - [ ] qt support
    

### do at a later veresion
- [ ] standard library
    - [ ] system
        - [ ] gpu
            - [ ] gpu picking
            - [ ] compute shaders
    - [ ] media
        - [ ] spectrum
            - [ ] FFT
            - [ ] convolution
            - [ ] time stretch
            - [ ] pitch shifting(phase vocoder)
            - [ ] formants
            - [ ] LPC
            - [ ] spectral envelope