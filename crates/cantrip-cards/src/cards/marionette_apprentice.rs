use cantrip_api::*;
use cantrip_mechanics::{effects, fabricate, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    abilities: &[
        fabricate::TRIGGER_1,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
            effects::each_opponent_loses_1_life,
            "Whenever another creature or artifact you control is put into a graveyard from the battlefield, each opponent loses 1 life.",
        ),
    ],
    ..oracle::MARIONETTE_APPRENTICE
};
