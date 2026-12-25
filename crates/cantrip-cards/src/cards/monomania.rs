use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target player chooses a card in their hand and discards the rest." The target player, not the caster, chooses the one card
/// kept (CR 701.9a); the rest are discarded together. With no card or one card in hand
/// nothing is discarded (the card's ruling).
fn keeps_one_and_discards_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let kept = choose::select(g, player, item.object, Purpose::Keep, hand.clone(), select::cards(select::exactly(1)))?;
    let rest: Vec<ObjectId> = hand.into_iter().filter(|card| !kept.contains(card)).collect();
    g.discard_together(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], keeps_one_and_discards_the_rest),
    ..oracle::MONOMANIA
};
