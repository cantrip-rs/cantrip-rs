use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all permanents. You discard your hand." (CR 701.13a, 701.9a, 608.2c): every permanent on the battlefield, whoever
/// controls it, is exiled in one move, then the caster's hand is discarded.
fn exile_all_permanents_then_discard_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().collect();
    g.exile_all(&permanents);
    g.discard_hand(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_all_permanents_then_discard_hand),
    ..oracle::APOCALYPSE
};
