use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// The ability is the equipped creature's own (CR 113.8, 613.1f): that creature's controller activates it, {Q} untaps that
/// creature, and "this creature" is it, not the Equipment.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{0}"), "Equip {0}")],
    delayed: &[ability(cost("{3}, {Q}"), effects::this_gets::<2, 2>, "{3}, {Q}: This creature gets +2/+2 until end of turn.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Equipped creature has \"{3}, {Q}: This creature gets +2/+2 until end of turn.\"",
    )],
    ..oracle::UMBRAL_MANTLE
};
