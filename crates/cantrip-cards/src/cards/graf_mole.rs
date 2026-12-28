use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
        effects::gain_life_amount::<3>,
        "Whenever you sacrifice a Clue, you gain 3 life.",
    )],
    ..oracle::GRAF_MOLE
};
