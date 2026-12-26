use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, regenerate, statics, targets};
use cantrip_oracle as oracle;

/// One continuous effect, applied in two layers (CR 613.6).
const TEXT: &str = "Enchanted creature gets +3/+3 and has trample.";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}"), regenerate::enchanted_creature, "{G}: Regenerate enchanted creature.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_trample, TEXT),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 3>, TEXT).continues(),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::GAEAS_EMBRACE
};
