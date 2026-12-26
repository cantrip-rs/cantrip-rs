use cantrip_api::*;
use cantrip_mechanics::{effects, library, tokens};
use cantrip_oracle as oracle;

/// "Draw a card, then add one mana of any color." (CR 121.1, 106.1b): the color is chosen after the draw. It targets nothing and could
/// add mana, but a loyalty ability is no mana ability (CR 605.1a), so it uses the stack.
fn draw_then_add_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    effects::add_one_mana_of_any_color(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), draw_then_add_mana, "+1: Draw a card, then add one mana of any color.").produces_mana(),
        ability(loyalty(-2), tokens::create_a_dragon_4_4, "\u{2212}2: Create a 4/4 red Dragon creature token with flying."),
        ability(
            loyalty(-8),
            library::put_any_number_of_dragon_creature_cards_onto_battlefield,
            "\u{2212}8: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::SARKHAN_UNBROKEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_4_4];
