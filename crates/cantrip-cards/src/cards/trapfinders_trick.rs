use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player reveals their hand and discards all Trap cards." (CR 701.20a, 701.9a): the whole hand is
/// revealed to all, with a Trap card in it or none, then its Trap cards are discarded together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let traps: Vec<_> = hand.into_iter().filter(|&id| g.chars(id).has_subtype(Subtype::Trap)).collect();
    g.discard_revealed(&traps);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::TRAPFINDERS_TRICK
};
