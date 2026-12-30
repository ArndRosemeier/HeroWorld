//! The steps of a frame of the game, in the order `frame_step` and `play`
//! (in `main.rs`) take them. Each works on the `Game` and says what else it
//! needs of the frame.
pub(crate) mod bench;
pub(crate) mod camera;
pub(crate) mod closeups;
pub(crate) mod crowd;
pub(crate) mod debug;
pub(crate) mod demos;
pub(crate) mod fight;
pub(crate) mod heroes;
pub(crate) mod hitchnote;
pub(crate) mod host;
pub(crate) mod hud;
pub(crate) mod input;
pub(crate) mod landmarks;
pub(crate) mod loading;
pub(crate) mod menus;
pub(crate) mod news;
pub(crate) mod people;
pub(crate) mod rides;
pub(crate) mod streetlife;
pub(crate) mod ticks;
pub(crate) mod title;
pub(crate) mod town;
pub(crate) mod traffic;
