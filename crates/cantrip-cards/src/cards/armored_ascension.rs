use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 for each Plains you control and has flying." (CR 613.1f, 613.4c, 303.4): one sentence in two
/// layers (CR 613.6). "You" is the Aura's controller (CR 109.5), whoever controls the enchanted creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_flying, "Enchanted creature gets +1/+1 for each Plains you control and has flying."),
        static_ability(
            Layer::PtModify,
            attached_object,
            lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Plains) }, false, 1, 1>,
            "Enchanted creature gets +1/+1 for each Plains you control and has flying.",
        )
        .continues(),
    ],
    ..oracle::ARMORED_ASCENSION
};
