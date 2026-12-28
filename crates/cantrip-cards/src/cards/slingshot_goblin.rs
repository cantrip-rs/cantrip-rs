use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(TAP),
        effects::damage_first_target::<2>,
        "{R}, {T}: This creature deals 2 damage to target blue creature.",
    )
    .targets(&[targets::creature_of_color::<{ Color::Blue as u8 }>()])],
    ..oracle::SLINGSHOT_GOBLIN
};
