use crate::pet::Activity;
use windows_sys::Win32::Media::Audio::{
    PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT,
};

#[derive(Default, PartialEq)]
pub enum Player {
    #[default]
    Silent,
    Background,
    Singing,
    Dancing,
}

impl Player {
    pub fn stop(&mut self) {
        self.update(false, Activity::Idle);
    }

    fn select(music: bool, activity: Activity) -> Self {
        match activity {
            Activity::Sing(_) => Self::Singing,
            Activity::Dance(_) => Self::Dancing,
            _ if music => Self::Background,
            _ => Self::Silent,
        }
    }

    pub fn update(&mut self, music: bool, activity: Activity) {
        let next = Self::select(music, activity);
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
            Self::Dancing => (include_bytes!("../assets/audio/dance.wav").as_ptr(), 0),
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
    assert!(Player::select(false, Activity::Idle) == Player::Silent);
    assert!(Player::select(true, Activity::Idle) == Player::Background);
    for music in [false, true] {
        assert!(Player::select(music, Activity::Sing(0.)) == Player::Singing);
        assert!(Player::select(music, Activity::Dance(0.)) == Player::Dancing);
    }
}
