use cantrip_api::*;
use cantrip_mechanics::each_discards_a_card;
use cantrip_oracle as oracle;

/// "Each other player discards a card. You draw a card for each card discarded this way." Every other player still in the
/// game chooses in turn order and the cards are discarded together (CR 701.9, 101.4); the caster draws one card for each card
/// that was actually discarded - none for a player with an empty hand (CR 608.2c).
fn syphon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let discarded = each_discards_a_card(g, &others, item.object)?;
    g.draw(item.controller, discarded.len() as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], syphon),
    ..oracle::SYPHON_MIND
};
