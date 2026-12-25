use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If you control a blue permanent" (CR 603.4): a permanent you control that is blue, read as the ability triggers and as it resolves.
fn you_control_a_blue_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).colors.has(blue))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, if you control a blue permanent, return target nonland permanent to its owner's hand.",
    )
    .targets(&[targets::NONLAND_PERMANENT])
    .condition(you_control_a_blue_permanent)],
    ..oracle::SEDRAXIS_ALCHEMIST
};
