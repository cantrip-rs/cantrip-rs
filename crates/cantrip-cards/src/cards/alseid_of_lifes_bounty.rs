use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature or enchantment you control" (CR 115.1): a creature or enchantment that the activating player controls.
fn creature_or_enchantment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "{1}, Sacrifice this creature: Target creature or enchantment you control gains protection from the color of your choice
/// until end of turn." The sacrifice is a cost (CR 118.8, 701.21a); the target and the color are chosen as the ability is put
/// on the stack and as it resolves (CR 601.2c, 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effects::target_creature_you_control_gains_protection_from_chosen_color,
        "{1}, Sacrifice this creature: Target creature or enchantment you control gains protection from the color of your choice until end of turn.",
    )
    .targets(&[target(creature_or_enchantment_you_control)])],
    ..oracle::ALSEID_OF_LIFES_BOUNTY
};
