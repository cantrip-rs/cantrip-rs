use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 5)
}

/// "You may mill three cards. Then if there are twenty or more cards in your graveyard, you may play the exiled card without
/// paying its mana cost" (CR 701.17a, 118.9, 608.2c): the "Then" is checked whether or not the mill happened.
fn mill_then_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_mill(g, item, 3)?;
    if g.graveyard_of(item.controller).len() >= 20 {
        play_exiled_card(g, item, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(
            YOUR_UPKEEP,
            mill_then_play,
            "At the beginning of your upkeep, you may mill three cards. Then if there are twenty or more cards in your graveyard, you may play the exiled card without paying its mana cost.",
        ),
    ],
    ..oracle::CEMETERY_TAMPERING
};
