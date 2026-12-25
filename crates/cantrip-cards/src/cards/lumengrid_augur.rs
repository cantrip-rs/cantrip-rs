use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Target player draws a card, then discards a card. If that player discards an artifact card this way, untap this creature."
/// (CR 121.1, 701.9a, 608.2c): the player discards a card of the hand the draw left them. That card is judged where the discard put
/// it, a graveyard or not; one put unrevealed into a hidden zone has no characteristics (CR 701.9c) and leaves the Augur tapped.
fn draw_then_discard_untap_for_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let discarded = effects::loot_discarding(g, player, item.object)?;
    if discarded.iter().any(|&card| hand::discarded_chars(&*g, card).is_some_and(|c| c.is(CardType::Artifact))) {
        g.untap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        draw_then_discard_untap_for_artifact,
        "{1}, {T}: Target player draws a card, then discards a card. If that player discards an artifact card this way, untap this creature.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::LUMENGRID_AUGUR
};
