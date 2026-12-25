use cantrip_api::*;
use cantrip_mechanics::{attractions, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION,
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a::<1>),
            tokens::create_a_clown_robot,
            "Whenever you roll a 1, create a 1/1 white Clown Robot artifact creature token.",
        ),
    ],
    ..oracle::COMPLAINTS_CLERK
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLOWN_ROBOT];
