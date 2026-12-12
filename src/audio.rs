use windows_sys::Win32::Media::Audio::{
    PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT,
};

#[derive(Default, PartialEq)]
pub enum Player {
    #[default]
    Silent,
    Background,
    Singing,
}

impl Player {
    pub fn stop(&mut self) {
        self.update(false, false);
    }

    fn select(music: bool, singing: bool) -> Self {
        if singing {
            Self::Singing
        } else if music {
            Self::Background
        } else {
            Self::Silent
        }
    }

    pub fn update(&mut self, music: bool, singing: bool) {
        let next = Self::select(music, singing);
        if *self == next {
            return;
        }
        let (data, flags) = match next {
            Self::Silent => (std::ptr::null(), 0),
            Self::Background => (
                include_bytes!("../assets/audio/sunny.wav").as_ptr(),
                SND_LOOP,
            ),
            Self::Singing => (include_bytes!("../assets/audio/sing.wav").as_ptr(), 0),
        };
        // SND_MEMORY reads raw WAV bytes. Embedded storage outlives asynchronous playback.
        let flags = if data.is_null() {
            0
        } else {
            flags | SND_MEMORY | SND_ASYNC | SND_NODEFAULT
        };
        if unsafe { PlaySoundW(data.cast(), std::ptr::null_mut(), flags) } == 0 {
            eprintln!("Unable to play audio");
        }
        *self = next;
    }
}
#[test]
fn song_takes_priority_over_background_preference() {
    assert!(Player::select(false, false) == Player::Silent);
    assert!(Player::select(true, false) == Player::Background);
    assert!(Player::select(false, true) == Player::Singing);
    assert!(Player::select(true, true) == Player::Singing);
}
