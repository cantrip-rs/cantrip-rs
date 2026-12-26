use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a, 702.5), "You control enchanted creature." (CR 613.1b, layer 2) and "Enchanted creature has
/// infect." (CR 613.1f, layer 6): the Aura's controller controls the creature while it stays attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        control_changing(attached_object, "You control enchanted creature."),
        static_ability(Layer::Ability, attached_object, statics::have_infect, "Enchanted creature has infect."),
    ],
    ..oracle::CORRUPTED_CONSCIENCE
};
