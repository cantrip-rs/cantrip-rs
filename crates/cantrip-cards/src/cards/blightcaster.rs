use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_SPELL_YOU_CAST,
        effects::may_have_target_creature_get_minus::<2>,
        "Whenever you cast an enchantment spell, you may have target creature get -2/-2 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BLIGHTCASTER
};
