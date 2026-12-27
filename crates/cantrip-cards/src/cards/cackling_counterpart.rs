use cantrip_api::*;
use cantrip_mechanics::{copy, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], copy::create_token_copy_of_target),
    ways: &[flashback::way(cost("{5}{U}{U}"), "Flashback {5}{U}{U}")],
    ..oracle::CACKLING_COUNTERPART
};
