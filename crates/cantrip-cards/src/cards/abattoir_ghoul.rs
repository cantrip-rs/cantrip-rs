use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dealt damage by this creature this turn dies" (CR 120.3, 603.10a): the creature the damage was dealt to is
/// the subject, read as it last was. "You gain life equal to that creature's toughness" uses that last-known toughness.
/// First strike is the printed keyword (CR 702.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
        effects::gain_life_equal_to_subject_toughness,
        "Whenever a creature dealt damage by this creature this turn dies, you gain life equal to that creature's toughness.",
    )],
    ..oracle::ABATTOIR_GHOUL
};
