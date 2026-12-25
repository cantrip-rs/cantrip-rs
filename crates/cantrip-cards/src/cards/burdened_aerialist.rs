use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_treasure, "When this creature enters, create a Treasure token."),
        triggered(
            triggers::YOU_SACRIFICE_A_TOKEN,
            effects::this_gains_flying,
            "Whenever you sacrifice a token, this creature gains flying until end of turn.",
        ),
    ],
    ..oracle::BURDENED_AERIALIST
};
