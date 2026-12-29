use cantrip_api::*;
use cantrip_mechanics::{attach, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::destroy_first_target, "{T}: Destroy target Aura attached to a creature.")
        .targets(&[attach::AURA_ATTACHED_TO_A_CREATURE])],
    ..oracle::DEVOUT_HARPIST
};
