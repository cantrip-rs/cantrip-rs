use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a, 702.5) and "Enchanted creature has infect" (CR 613.1f, layer 6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_infect, "Enchanted creature has infect.")],
    ..oracle::PHYRESIS
};
