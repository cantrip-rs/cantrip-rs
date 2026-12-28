use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{R}").and(TAP),
        effects::damage_first_target::<2>,
        "{B}{R}, {T}: This creature deals 2 damage to target white creature.",
    )
    .targets(&[targets::creature_of_color::<{ Color::White as u8 }>()])],
    ..oracle::SHAUKUS_MINION
};
