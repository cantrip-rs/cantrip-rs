use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "Tap up to one target creature and put a stun counter on it" (CR 115.6, 701.26a, 122.1d), as this spell is cast (CR 603.2): the
/// trigger resolves before the spell and even if the spell is countered.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::tap_and_stun::<1>,
        "When you cast this spell, tap up to one target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)",
    )
    .targets(&[up_to_one(targets::CREATURE.filter)])],
    ..oracle::PETRIFYING_MEDDLER
};
