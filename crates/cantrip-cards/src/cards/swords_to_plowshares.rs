use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::exile_first_target_its_controller_gains_its_power),
    ..oracle::SWORDS_TO_PLOWSHARES
};
