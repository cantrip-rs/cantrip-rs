use cantrip_api::*;
use cantrip_mechanics::{choose, prowl, select, targets};
use cantrip_oracle as oracle;

/// "Target player reveals three cards from their hand. You choose two of them. That player discards those cards." (CR 701.20a,
/// 701.9, 608.2d, 609.3): the target player picks which three, all of them when the hand holds no more; the spell's controller
/// picks two of those, or the one there is, and they are discarded together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if hand.is_empty() {
        return Ok(());
    }
    let revealed = choose::select(g, player, item.object, Purpose::Reveal, hand, Selection::new(select::as_many_as_can(3)))?;
    g.reveal(player, &revealed);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Discard, revealed, Selection::new(select::as_many_as_can(2)))?;
    g.discard_revealed(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{1}{B}"), "Prowl {1}{B}")],
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::NOGGIN_WHACK
};
