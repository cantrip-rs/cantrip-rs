use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp
/// (CR 613.7e). "Enchanted creature gets +2/+2." (CR 613.4c, layer 7c) and "has flying." (CR 613.1f, layer 6), for as long as
/// it is attached. Hypnotic Siren has the same control and flying with +1/+1.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        control_changing(attached_object, "You control enchanted creature."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(Layer::Ability, attached_object, statics::have_flying, "Enchanted creature has flying."),
    ],
    ..oracle::SPIRIT_AWAY
};
