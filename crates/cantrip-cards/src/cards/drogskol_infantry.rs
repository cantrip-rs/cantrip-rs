use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2." (CR 613.4c, 303.4e): the Aura's layer 7c change to the creature it is attached to.
pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::DROGSKOL_ARMAMENTS
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{3}{W}"), "Disturb {3}{W}")],
    back: Some(&BACK),
    ..oracle::DROGSKOL_INFANTRY
};
