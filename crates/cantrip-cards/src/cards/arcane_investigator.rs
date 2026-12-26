use cantrip_api::*;
use cantrip_mechanics::{effects, library::{look_at_top, Rest}};
use cantrip_oracle as oracle;

/// "Search the Room — {5}{U}: Roll a d20. 1—9 | Draw a card. 10—20 | Look at the top three cards of your library.
/// Put one of them into your hand and the rest on the bottom of your library in any order." (CR 701.20e, 609.3.)
fn search_the_room(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::draw_a_card(g, item),
        10..=20 => look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, Rest::BottomChosen).map(drop),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{U}"),
        search_the_room,
        "Search the Room \u{2014} {5}{U}: Roll a d20. 1\u{2014}9 | Draw a card. 10\u{2014}20 | Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
    )],
    ..oracle::ARCANE_INVESTIGATOR
};
