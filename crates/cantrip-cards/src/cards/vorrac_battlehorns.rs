use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::combat::one_blocker_at_most;
use cantrip_mechanics::statics::have_trample;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_trample,
        "Equipped creature has trample and can't be blocked by more than one creature.",
    )],
    // A rule of the Equipment's, not an ability the creature has (CR 113.1a, 509.1b).
    blocker_limits: &[one_blocker_at_most],
    ..oracle::VORRAC_BATTLEHORNS
};
