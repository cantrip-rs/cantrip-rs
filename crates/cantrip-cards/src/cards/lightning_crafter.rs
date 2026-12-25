use cantrip_api::*;
use cantrip_mechanics::{champion, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::A_GOBLIN_OR_SHAMAN,
        champion::WHEN_THIS_LEAVES,
        ability(TAP, effects::damage_first_target::<3>, "{T}: This creature deals 3 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::LIGHTNING_CRAFTER
};
