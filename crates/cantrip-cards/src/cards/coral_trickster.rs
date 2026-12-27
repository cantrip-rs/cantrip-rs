use cantrip_api::*;
use cantrip_mechanics::{choose, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "You may tap or untap target permanent" (CR 701.26, 608.2d): the target is chosen as the trigger goes on the stack (CR 603.3d),
/// and as it resolves its controller chooses Tap, Untap or Do nothing; nothing if the permanent is gone (CR 608.2b). Morph {U}
/// (CR 702.37a).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[triggered(THIS_TURNED_FACE_UP, tap_or_untap, "When this creature is turned face up, you may tap or untap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::CORAL_TRICKSTER
};
