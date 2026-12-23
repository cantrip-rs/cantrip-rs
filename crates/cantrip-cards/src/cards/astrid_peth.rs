use cantrip_api::*;
use cantrip_mechanics::explore;
use cantrip_mechanics::tokens::{self, FOOD};
use cantrip_mechanics::triggers::{THIS_ENTERS_OR_ATTACKS, YOU_SACRIFICE_A_CLUE_OR_FOOD};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, tokens::create_a_food_token, "Whenever Astrid Peth enters or attacks, create a Food token."),
        triggered(
            YOU_SACRIFICE_A_CLUE_OR_FOOD,
            |g, item| explore(g, item.object),
            "Brand-new Sky \u{2014} Whenever you sacrifice a Clue or Food, Astrid Peth explores.",
        ),
    ],
    ..oracle::ASTRID_PETH
};

/// The Food token it makes.
pub static EXTRA: &[&CardDef] = &[&FOOD];
