use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a green card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order." (CR 401.4, 701.20). "Green" is a word of this card's rules text, and a
/// card is green by its colours (CR 105.2).
fn look_for_a_green_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    library::look_at_top(g, item.controller, item.object, 5, (0, 1), true, |c| c.colors.has(green), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_green_card,
        "When this creature enters, look at the top five cards of your library. You may reveal a green card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SKALLA_WOLF
};
