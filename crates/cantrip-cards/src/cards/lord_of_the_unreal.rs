use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Illusion creatures you control get +1/+1 and have hexproof.";

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): hexproof in layer 6, then +1/+1 in layer 7c.
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Illusion) }>, statics::have_hexproof, TEXT),
        static_ability(Layer::PtModify, statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Illusion) }>, statics::plus_pt::<1, 1>, TEXT)
            .continues(),
    ],
    ..oracle::LORD_OF_THE_UNREAL
};
