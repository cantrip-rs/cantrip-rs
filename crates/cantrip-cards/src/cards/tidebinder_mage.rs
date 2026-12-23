use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target red or green creature an opponent controls" (CR 115.1, 105.2): a creature an opponent of the ability's controller
/// controls that is red, green, or both (the opponent filter and the color filter together).
fn red_or_green_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && (targets::creature_of_either_color::<{ Color::Red as u8 }, { Color::Green as u8 }>().filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_target_while_you_control_source,
        "When this creature enters, tap target red or green creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature.",
    )
    .targets(&[target(red_or_green_creature_an_opponent_controls)])],
    ..oracle::TIDEBINDER_MAGE
};
