use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::OPPONENT]),
        soulshift::trigger::<2>("Soulshift 2"),
    ],
    ..oracle::THIEF_OF_HOPE
};
