//! Living metal (CR 702.161a): "During your turn, this permanent is an artifact creature in addition to its other types."
//!
//! A Vehicle with living metal lists `LIVING_METAL` among its `statics`, and nothing else: it keeps the power and toughness
//! printed on it (CR 301.7a), every other type and its Vehicle subtype, needs no crew, and is as much a creature as any other
//! while it is its controller's turn - it can attack, be targeted and die as one.

use crate::statics::{artifact_creature_too, itself_during_your_turn};
use cantrip_api::*;

/// "Living metal": only the permanent itself, only while its controller is the active player (CR 102.1), asked again whenever
/// characteristics are computed. The Vehicle faces of Ultra Magnus, Slicer, Goldbug and the other Transformers print it.
pub const LIVING_METAL: StaticDef = static_ability(
    Layer::Type,
    itself_during_your_turn,
    artifact_creature_too,
    "Living metal (During your turn, this Vehicle is also a creature.)",
);
