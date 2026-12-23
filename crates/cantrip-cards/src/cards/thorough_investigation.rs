use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ATTACK, |g, item| tokens::investigate(g, item.controller), "Whenever you attack, investigate."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            effects::venture_into_the_dungeon,
            "Whenever you sacrifice a Clue, venture into the dungeon.",
        ),
    ],
    ..oracle::THOROUGH_INVESTIGATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
