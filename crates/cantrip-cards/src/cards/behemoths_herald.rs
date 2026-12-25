use cantrip_api::*;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

/// "Sacrifice a red creature, a green creature, and a white creature" (CR 118.3): three creatures you control, one of each color (`select::three_colors`).
const RED_GREEN_WHITE: Part = select::three_colors(Color::Red, Color::Green, Color::White, "a red creature, a green creature, and a white creature");

/// "Search your library for a card named Godsire, put it onto the battlefield, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_named_to_battlefield(g, item, &super::godsire::CARD, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}, {T}").and(sacrifice_together(3, statics::creature_you_control, &RED_GREEN_WHITE)),
        search,
        "{2}{G}, {T}, Sacrifice a red creature, a green creature, and a white creature: Search your library for a card named Godsire, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::BEHEMOTHS_HERALD
};
