use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

const OTHERS: &str = "Other Centaur creatures you control get +1/+1 and have vigilance and trample.";

/// Vigilance and trample are core keywords. "Other Centaur creatures you control get +1/+1 and have vigilance and trample."
/// (CR 604.1, 613.1f, 613.4c): one continuous effect over two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Centaur) }>, statics::have_vigilance_and_trample, OTHERS),
        static_ability(Layer::PtModify, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Centaur) }>, statics::plus_pt::<1, 1>, OTHERS)
            .continues(),
    ],
    ..oracle::PHERES_BAND_WARCHIEF
};
