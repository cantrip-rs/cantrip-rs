use cantrip_api::*;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

/// "Sacrifice a green creature, a white creature, and a blue creature" (CR 118.3): three creatures you control, one of each color (`select::three_colors`).
const GREEN_WHITE_BLUE: Part = select::three_colors(Color::Green, Color::White, Color::Blue, "a green creature, a white creature, and a blue creature");

/// "Search your library for a card named Empyrial Archangel, put it onto the battlefield, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_named_to_battlefield(g, item, &super::empyrial_archangel::CARD, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}, {T}").and(sacrifice_together(3, statics::creature_you_control, &GREEN_WHITE_BLUE)),
        search,
        "{2}{W}, {T}, Sacrifice a green creature, a white creature, and a blue creature: Search your library for a card named Empyrial Archangel, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::ANGELS_HERALD
};
