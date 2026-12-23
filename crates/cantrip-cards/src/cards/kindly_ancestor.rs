use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::statics::have_lifelink;
use cantrip_mechanics::{disturb, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has lifelink." (CR 702.15, 613.1f): a layer 6 grant to the creature the Aura is attached to.
pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, have_lifelink, "Enchanted creature has lifelink.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::ANCESTORS_EMBRACE
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{1}{W}"), "Disturb {1}{W}")],
    back: Some(&BACK),
    ..oracle::KINDLY_ANCESTOR
};
