use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Zombie you control enters, each opponent loses 1 life and you gain 1 life." (CR 603.1): the Zombie that
/// enters must be another creature than this one, and it is checked for the Zombie subtype as it enters.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Zombie) }>),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever another Zombie you control enters, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::WAYWARD_SERVANT
};
