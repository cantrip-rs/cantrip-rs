use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand.
/// Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4).
fn look_at_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 5, select::creature_cards(select::up_to(1)), true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::TWO_OR_MORE_CREATURES_YOU_CONTROL_ATTACK_A_PLAYER,
        look_at_top_five,
        "Whenever two or more creatures you control attack a player, look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::HORN_OF_THE_MARK
};
