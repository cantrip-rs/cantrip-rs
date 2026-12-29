use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_oracle as oracle;

/// "Equipped creature has \"{1}, {T}: Scry 1.\"" (CR 613.1f): the activated ability the Eye lists in `delayed`, given to the
/// equipped creature by a static ability at layer 6. Its controller pays the cost and scries; the creature is its source.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    delayed: &[ability(cost("{1}").and(TAP), effects::scry_one, "{1}, {T}: Scry 1.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Equipped creature has \"{1}, {T}: Scry 1.\"",
    )],
    ..oracle::WITCHES_EYE
};
