use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::{statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 for each land you control and has trample." (CR 613.1f, 613.4c): one sentence in two layers
/// (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Enchanted creature gets +1/+1 for each land you control and has trample."),
        static_ability(
            Layer::PtModify,
            attached_object,
            statics::plus_one_plus_one_per_land_you_control,
            "Enchanted creature gets +1/+1 for each land you control and has trample.",
        )
        .continues(),
    ],
    ..oracle::CRYSTALLINE_ARMOR
};
