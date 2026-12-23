use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "{5}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4): the cards are looked at and the one
/// chosen is revealed and put into the hand; with no creature among them nobody is asked, and the rest go to the bottom in a
/// random order (the order is not the player's to choose).
fn look_at_top_four_reveal_creature_into_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 4, select::creature_cards(select::up_to(1)), true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{G}").and(TAP),
        look_at_top_four_reveal_creature_into_hand,
        "{5}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::BRIGHTWOOD_TRACKER
};
