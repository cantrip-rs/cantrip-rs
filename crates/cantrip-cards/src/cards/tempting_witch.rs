use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{effects, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_food_token, "When this creature enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        ability(
            cost("{2}, {T}").and(Cost::sacrifice(1, filters::food)),
            effects::target_player_loses_life::<3>,
            "{2}, {T}, Sacrifice a Food: Target player loses 3 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::TEMPTING_WITCH
};
