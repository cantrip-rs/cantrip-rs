use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_creature_you_control_dies),
            |g, item| tokens::investigate(g, item.controller),
            "Whenever a nontoken creature you control dies, investigate.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            tokens::create_human_soldiers::<1>,
            "Whenever you sacrifice a Clue, create a 1/1 white Human Soldier creature token.",
        ),
    ],
    ..oracle::ULVENWALD_MYSTERIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::HUMAN_SOLDIER];
