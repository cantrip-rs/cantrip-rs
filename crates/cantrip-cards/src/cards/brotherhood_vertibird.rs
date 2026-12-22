use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        characteristic_defining(Layer::PtDefine, statics::power_is_artifacts_you_control, "Brotherhood Vertibird's power is equal to the number of artifacts you control.").lost_pt(0, 4),
    ],
    abilities: &[
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or greater: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::BROTHERHOOD_VERTIBIRD
};
