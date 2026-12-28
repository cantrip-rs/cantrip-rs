use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{G}"), "Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CAST_OR_CYCLE_THIS,
            tokens::create_an_eldrazi_spawn,
            "When you cast or cycle Warped Tusker, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
        ),
    ],
    ..oracle::WARPED_TUSKER
};
