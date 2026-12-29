use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Zombie cards from your graveyard": any card with the type, read through the words of this card's text (CR 612.2).
fn zombie_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Zombie])
}

/// "Where X is the number of opponents you have" (CR 603.3d): counted as the ability is put on the stack.
fn your_opponents(q: &dyn Query, asker: &Asker) -> u32 {
    q.state().opponents(asker.controller).count() as u32
}

/// Menace is the core's. "When this creature enters, return up to X target Zombie cards from your graveyard to the
/// battlefield" (CR 601.2c, 110.2a): those still legal enter together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_targets_to_battlefield,
        "When this creature enters, return up to X target Zombie cards from your graveyard to the battlefield, where X is the number of opponents you have.",
    )
    .targets(&[target(zombie_card_in_your_graveyard).between(0, TargetSpec::COUNTED)])
    .counted_by(your_opponents)],
    ..oracle::ROT_HULK
};
