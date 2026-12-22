use cantrip_api::*;
use cantrip_mechanics::{library, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{G}{U}"), "Mutate {G}{U}")],
    abilities: &[ability(
        cost("{1}").and(TAP),
        |g, item| library::look_at_top_land_onto_battlefield_else_hand(g, item, false),
        "{1}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.",
    )],
    ..oracle::PARCELBEAST
};
