use cantrip_api::*;
use cantrip_mechanics::{choose, party, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent reveals a number of cards from their hand equal to the number of creatures in your party. You choose one of
/// those cards. That player discards that card" (CR 700.8a, CR 701.20a, 701.9, 608.2d): the party is counted once, as the ability
/// resolves. The opponent reveals up to that many (all of the hand when it holds fewer); the controller chooses one of the
/// revealed cards. An empty hand, or no party, reveals nothing; a target that is no longer legal does nothing (CR 608.2b).
fn reveal_and_discard_one_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let count = party::size(g, item.controller);
    if hand.is_empty() || count == 0 {
        return Ok(());
    }
    let rule = Selection::new(select::as_many_as_can(count));
    let revealed = choose::select(g, player, item.object, Purpose::Reveal, hand, rule)?;
    g.reveal(player, &revealed);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Discard, revealed, Selection::new(select::exactly(1)))?;
    g.discard_revealed(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reveal_and_discard_one_you_choose,
        "When this creature enters, target opponent reveals a number of cards from their hand equal to the number of creatures in your party. You choose one of those cards. That player discards that card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ACQUISITIONS_EXPERT
};
