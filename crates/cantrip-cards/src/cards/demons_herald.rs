use cantrip_api::*;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

/// "Sacrifice a blue creature, a black creature, and a red creature" (CR 118.3): three creatures you control, one of each color (`select::three_colors`).
const BLUE_BLACK_RED: Part = select::three_colors(Color::Blue, Color::Black, Color::Red, "a blue creature, a black creature, and a red creature");

/// "Search your library for a card named Prince of Thralls, put it onto the battlefield, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_named_to_battlefield(g, item, &super::prince_of_thralls::CARD, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}, {T}").and(sacrifice_together(3, statics::creature_you_control, &BLUE_BLACK_RED)),
        search,
        "{2}{B}, {T}, Sacrifice a blue creature, a black creature, and a red creature: Search your library for a card named Prince of Thralls, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::DEMONS_HERALD
};
