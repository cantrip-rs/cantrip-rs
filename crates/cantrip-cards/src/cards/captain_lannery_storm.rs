use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, tokens::create_a_treasure, "Whenever Captain Lannery Storm attacks, create a Treasure token."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Treasure) }>),
            effects::this_gets::<1, 0>,
            "Whenever you sacrifice a Treasure, Captain Lannery Storm gets +1/+0 until end of turn.",
        ),
    ],
    ..oracle::CAPTAIN_LANNERY_STORM
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
