use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_a_white_flying_spirit,
            "When this creature enters, create a 1/1 white Spirit creature token with flying.",
        ),
        ability(cost("{3}{W}").and(EXILE_THIS), effects::exile_first_target, "{3}{W}, Exile this creature: Exile target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::HANGED_EXECUTIONER
};
