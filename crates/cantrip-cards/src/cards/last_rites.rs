use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Discard any number of cards. Target player reveals their hand, then you choose a nonland card from it for each card discarded
/// this way. That player discards those cards." (CR 701.9a, 701.20a, 608.2c): the count is the number discarded as it resolves, 0
/// too; the hand is revealed either way, as many nonland cards as there are up to that number are chosen, and they are discarded
/// together. With the target illegal nothing is discarded (CR 608.2b); you may target yourself.
fn last_rites(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(you)).to_vec();
    let cards = choose::any_number_of(g, you, item.object, Purpose::Discard, "", hand.clone(), hand)?;
    let discarded = g.discard_together(&cards).len() as u32;
    g.end_sentence();
    let theirs: Vec<ObjectId> = g.state().zone(Zone::hand(player)).to_vec();
    if !theirs.is_empty() {
        g.reveal(player, &theirs);
    }
    if discarded == 0 {
        return Ok(());
    }
    let rule = Selection::of(select::as_many_as_can(discarded), &[select::NONLAND]).called("nonland");
    let chosen = choose::select(g, you, item.object, Purpose::TakeFromHand, theirs, rule)?;
    g.end_sentence();
    g.discard_revealed(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], last_rites), ..oracle::LAST_RITES };
