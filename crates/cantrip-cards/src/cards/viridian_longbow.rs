use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Equipped creature has "{T}: This creature deals 1 damage to any target."" (CR 613.1f, 113.8): the ability is the creature's
/// own, so the creature is the source of the damage.
pub static CARD: CardDef = CardDef {
    abilities: &[attach::equip(mana("{3}"), "Equip {3}")],
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::has_delayed_ability::<0>,
        "Equipped creature has \"{T}: This creature deals 1 damage to any target.\"",
    )],
    ..oracle::VIRIDIAN_LONGBOW
};
