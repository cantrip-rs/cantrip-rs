use cantrip_api::*;
use cantrip_mechanics::{discover, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, discover::discover_n::<3>, "When this creature enters, if you cast it, discover 3.").condition(triggers::if_you_cast_it)],
    ..oracle::GEOLOGICAL_APPRAISER
};
