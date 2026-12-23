use cantrip_api::*;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

/// "Sacrifice a black creature, a red creature, and a green creature" (CR 118.3): three creatures you control, one of each color (`select::three_colors`).
const BLACK_RED_GREEN: Part = select::three_colors(Color::Black, Color::Red, Color::Green, "a black creature, a red creature, and a green creature");

/// "Search your library for a card named Hellkite Overlord, put it onto the battlefield, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_named_to_battlefield(g, item, &super::hellkite_overlord::CARD, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}, {T}").and(sacrifice_together(3, statics::creature_you_control, &BLACK_RED_GREEN)),
        search,
        "{2}{R}, {T}, Sacrifice a black creature, a red creature, and a green creature: Search your library for a card named Hellkite Overlord, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::DRAGONS_HERALD
};
