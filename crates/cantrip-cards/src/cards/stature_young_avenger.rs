use cantrip_api::*;
use cantrip_mechanics::{effects::this_base_pt_until_end_of_turn, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, Stature has base power and toughness 4/4 until end of turn." (CR 603.2, 613.4b, 611.2a).
/// The setting is layer 7b, so counters and +X/+X still apply on top.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        this_base_pt_until_end_of_turn::<4, 4>,
        "Whenever you cast a noncreature spell, Stature has base power and toughness 4/4 until end of turn.",
    )],
    ..oracle::STATURE_YOUNG_AVENGER
};
