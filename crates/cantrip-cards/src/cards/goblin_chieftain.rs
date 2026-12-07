use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Other Goblin creatures you control get +1/+1 and have haste.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>, statics::have_haste, TEXT),
        static_ability(Layer::PtModify, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>, statics::plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::GOBLIN_CHIEFTAIN
};
