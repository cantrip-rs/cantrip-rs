use cantrip_api::*;
use cantrip_mechanics::{library, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, filters::creature)),
        library::exile_top_card_play_this_turn,
        "{1}, Sacrifice a creature: Exile the top card of your library. You may play that card this turn. (You still pay its costs. You can play a land this way only if you have an available land play remaining.)",
    )],
    ..oracle::DARK_DWELLER_ORACLE
};
