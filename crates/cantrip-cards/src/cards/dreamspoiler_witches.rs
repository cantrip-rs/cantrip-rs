use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        effects::may_have_target_creature_get_minus::<1>,
        "Whenever you cast a spell during an opponent's turn, you may have target creature get -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DREAMSPOILER_WITCHES
};
