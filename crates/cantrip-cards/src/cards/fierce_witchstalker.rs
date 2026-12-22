use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)",
    ],
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_food_token, "When this creature enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    ],
    ..oracle::FIERCE_WITCHSTALKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
