use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "A black card": the color word read through this spell's words (CR 105.2, 612.2).
fn black_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

/// "Target player reveals their hand. You choose a nonland card from it. That player discards that card." (CR 701.20a, 701.9a).
/// The target may be the caster. Nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_nonland_from_revealed_hand(g, item, player)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    // "You may exile a black card from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(1, black_card), ZoneKind::Hand, "Exile a black card from your hand")],
    ..oracle::UNMASK
};
