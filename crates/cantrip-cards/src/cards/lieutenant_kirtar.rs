use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Flying comes from the oracle keywords, so only the activated ability is written here.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(SACRIFICE_THIS),
        effects::exile_first_target,
        "{1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::LIEUTENANT_KIRTAR
};
