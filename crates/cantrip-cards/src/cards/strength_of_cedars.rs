use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_plus_x_x_for_lands_you_control),
    ..oracle::STRENGTH_OF_CEDARS
};
