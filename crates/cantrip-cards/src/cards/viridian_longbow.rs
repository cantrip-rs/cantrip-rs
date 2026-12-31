use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::grant_delayed_ability;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Equipment: the equipped creature has "{T}: This creature deals 1 damage to any target" (CR 613.1f, 113.6, 602.1, 120.3a),
/// an activated ability of the creature itself, so the creature is the source of the damage; Equip {3} (CR 702.6a, 601.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        grant_delayed_ability,
        "Equipped creature has \"{T}: This creature deals 1 damage to any target.\"",
    )],
    ..oracle::VIRIDIAN_LONGBOW
};
