use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

fn another_creature_with_shadow(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::has_shadow_creature(q, id))
}

/// Two abilities linked by the exiled card (CR 607.2a), not an "until" exile (CR 610.3): if this creature leaves before the first
/// resolves, the second has already found nothing to return and the card stays exiled.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::exile_first_target_with_this, "When this creature enters, exile another target creature with shadow.")
            .targets(&[target(another_creature_with_shadow)]),
        triggered(THIS_LEAVES, effects::return_exiled_to_battlefield, "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    ],
    ..oracle::FACELESS_DEVOURER
};
