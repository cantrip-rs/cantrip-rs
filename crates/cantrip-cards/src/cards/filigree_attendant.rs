use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        characteristic_defining(Layer::PtDefine, statics::power_is_artifacts_you_control, "Filigree Attendant's power is equal to the number of artifacts you control.").lost_pt(0, 3),
    ],
    ..oracle::FILIGREE_ATTENDANT
};
