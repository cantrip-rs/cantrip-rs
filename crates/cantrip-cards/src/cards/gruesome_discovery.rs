use cantrip_api::*;
use cantrip_mechanics::{choose, discard_chosen, history, select, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards. Morbid — If a creature died this turn, instead that player reveals their hand, you choose two cards
/// from it, then that player discards those cards." (CR 608.2c, 700.4, 701.9a, 701.20a.) Whether a creature died is looked at as the spell
/// resolves. The chosen cards are as many as two of the hand allow, and are discarded together; nothing happens if the target is no longer
/// legal (CR 608.2b).
fn discard_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if history::creatures_died_this_turn(g, None) == 0 {
        discard_chosen(g, player, item.object, 2)?;
        return Ok(());
    }
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let chosen = choose::select(g, item.controller, item.object, Purpose::TakeFromHand, hand, select::cards(select::as_many_as_can(2)))?;
    g.discard_revealed(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], discard_two),
    ..oracle::GRUESOME_DISCOVERY
};
