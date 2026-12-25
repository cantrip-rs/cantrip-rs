use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(sacrifice(1, filters::creature)),
        effects::first_target_cant_attack_this_turn,
        "{W}, Sacrifice a creature: Target creature can't attack this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MARTYRED_RUSALKA
};
