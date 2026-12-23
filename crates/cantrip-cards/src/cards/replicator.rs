use cantrip_api::*;
use cantrip_mechanics::{copy, tokens};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_food_token, "When this artifact enters, create a Food token."),
        ability(cost("{2}, {T}"), copy::create_tapped_token_copy_of_target, "{2}, {T}: Create a tapped token that's a copy of target token you control.")
            .targets(&[targets::TOKEN_YOU_CONTROL]),
    ],
    ..oracle::REPLICATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
