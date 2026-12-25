use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::destroy_all_other_creatures, "Whenever this creature attacks, destroy all other creatures.")],
    ..oracle::NOVABLAST_WURM
};
