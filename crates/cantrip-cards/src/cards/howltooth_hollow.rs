use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::{mana, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 4)
}

/// "You may play the exiled card without paying its mana cost if each player has no cards in hand" (CR 118.9, 608.2g), checked as
/// the ability resolves, every player in turn order.
fn play_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    if players.iter().any(|&p| !g.hand_of(p).is_empty()) {
        return Ok(());
    }
    play_exiled_card(g, item, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(cost("{B}").and(TAP), play_the_exiled_card, "{B}, {T}: You may play the exiled card without paying its mana cost if each player has no cards in hand."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::HOWLTOOTH_HOLLOW
};
