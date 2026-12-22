use cantrip_api::*;
use cantrip_mechanics::{effects, spectacle, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)], effects::return_each_target_to_hand),
    ways: &[spectacle::way(mana("{1}{B}"), "Spectacle {1}{B}")],
    ..oracle::DEAD_REVELS
};
