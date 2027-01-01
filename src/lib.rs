//! glTF 2.0 loading and skeletal animation for Blinc.
//!
//! The [`gltf`](crate::gltf) module reads `.glb` and `.gltf` files and maps meshes,
//! materials, nodes, skins and animations into `blinc_core` types. The
//! [`skeleton`](crate::skeleton) module plays the animations: it evaluates the clips each
//! frame and emits GPU-ready skinning matrices.
//!
//! ```ignore
//! use blinc_game_kit::gltf::load_glb;
//! use blinc_game_kit::skeleton::{Pose, Player};
//!
//! let scene = load_glb(&bytes)?;
//! let mut player = Player::new(&scene.skeletons[0], &scene.animations[0]);
//! ```
//!
//! See the per-module docs for the loader and the poser.

pub mod gltf;
pub mod skeleton;
