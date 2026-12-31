use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Cleric) }>),
            effects::gain_life_amount::<1>,
            "Whenever another Cleric you control enters, you gain 1 life.",
        ),
        triggered(
            triggers::YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN,
            effects::plus_one_counter_on_this,
            "Whenever you gain life for the first time each turn, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::CLERIC_OF_LIFES_BOND
};
