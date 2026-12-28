use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}").and(sacrifice(1, filters::creature)), tokens::create_two_treasures, "{2}{B}, Sacrifice a creature: Create two Treasure tokens."),
        ability(sacrifice(3, filters::treasure), effects::draw_a_card, "Sacrifice three Treasures: Draw a card."),
    ],
    ..oracle::RUTHLESS_KNAVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
