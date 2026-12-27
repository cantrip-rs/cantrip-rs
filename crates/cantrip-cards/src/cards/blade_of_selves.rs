use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::myriad;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_oracle as oracle;

/// Myriad's exile is the first delayed ability (`myriad`), so the myriad the creature gains is the second. Each Blade gives
/// its own instance, which triggers separately (CR 702.116b).
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{4}"), "Equip {4}")],
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    statics: &[static_ability(Layer::Ability, attached_object, has_delayed_ability::<1>, "Equipped creature has myriad.")],
    ..oracle::BLADE_OF_SELVES
};
