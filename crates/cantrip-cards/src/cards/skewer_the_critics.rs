use cantrip_api::*;
use cantrip_mechanics::{effects, spectacle, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    ways: &[spectacle::way(mana("{R}"), "Spectacle {R}")],
    ..oracle::SKEWER_THE_CRITICS
};
