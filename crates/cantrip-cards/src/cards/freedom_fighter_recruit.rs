use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(Layer::PtDefine, statics::power_is_creatures_you_control, "Freedom Fighter Recruit's power is equal to the number of creatures you control.").lost_pt(0, 2),
    ],
    ..oracle::FREEDOM_FIGHTER_RECRUIT
};
