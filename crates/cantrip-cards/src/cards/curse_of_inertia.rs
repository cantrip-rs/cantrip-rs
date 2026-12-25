use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

/// "That attacking player may tap or untap target permanent of their choice." (CR 603.3d, 701.26, 608.2d): the attacking player (the
/// ability's subject) chooses the target as the ability is put on the stack, and Tap, Untap or Do nothing as it resolves. The
/// ability is still the Curse's controller's, so hexproof and ward ask about that player (CR 702.11b, 702.21a).
fn that_player_may_tap_or_untap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(player), Some(permanent)) = (item.subject.player(), targets::object(g, item, 0)) else { return Ok(()) };
    let card = g.card_id(&CARD);
    match choose::one_of(g, player, item.object, vec![Label::Card(card, 0), Label::Card(card, 1), Label::Card(card, 2)])? {
        0 => g.tap(permanent),
        1 => g.untap(permanent),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        triggers::PLAYER_ATTACKS_ENCHANTED_PLAYER,
        that_player_may_tap_or_untap_target,
        "Whenever a player attacks enchanted player with one or more creatures, that attacking player may tap or untap target permanent of their choice.",
    )
    .targets(&[targets::PERMANENT])
    .subject_chooses_targets()
    .once_per_batch()
    .batch_by_data()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_INERTIA
};
