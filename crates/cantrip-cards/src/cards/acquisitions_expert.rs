use cantrip_api::*;
use cantrip_mechanics::{hand, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent reveals a number of cards from their hand equal to the number of creatures in your party. You choose one of
/// those cards. That player discards that card" (CR 700.8a, CR 701.20a, 701.9, 608.2d): the party is counted once, as the ability
/// resolves. The opponent reveals up to that many (all of the hand when it holds fewer); the controller chooses one of the
/// revealed cards. An empty hand, or no party, reveals nothing; a target that is no longer legal does nothing (CR 608.2b).
fn reveal_and_discard_one_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = party::size(g, item.controller);
    hand::reveals_some_you_choose_one_to_discard(g, item, player, count)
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
