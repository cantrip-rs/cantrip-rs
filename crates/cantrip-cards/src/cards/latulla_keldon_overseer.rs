use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{R}").and(TAP).and(discard_cards(2)), effects::damage_first_target_x, "{X}{R}, {T}, Discard two cards: Latulla deals X damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::LATULLA_KELDON_OVERSEER
};
