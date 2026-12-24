use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::add_mana_of_kind::<{ Mana::R as u8 }, 3>, "When this creature enters, if you cast it from your hand, add {R}{R}{R}.")
        .produces_mana()
        .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::COAL_STOKER
};
