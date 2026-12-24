use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::statics::have_double_strike;
use cantrip_mechanics::{disturb, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has double strike." (CR 702.4, 613.1f): a layer 6 grant to the creature the Aura is attached to.
pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, have_double_strike, "Enchanted creature has double strike.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::TWINBLADE_INVOCATION
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{2}{W}"), "Disturb {2}{W}")],
    back: Some(&BACK),
    ..oracle::TWINBLADE_GEIST
};
