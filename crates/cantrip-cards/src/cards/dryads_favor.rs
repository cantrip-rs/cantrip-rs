use cantrip_api::*;
use cantrip_mechanics::{attach, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has forestwalk." (CR 613.1f, 702.14). Forest is a word of its text (CR 612.2).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::have_landwalk::<{ lands::sub(Subtype::Forest) }>,
        "Enchanted creature has forestwalk.",
    )],
    ..oracle::DRYADS_FAVOR
};
