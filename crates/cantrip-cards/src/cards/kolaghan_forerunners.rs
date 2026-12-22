use cantrip_api::*;
use cantrip_mechanics::dash;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    statics: &[
        characteristic_defining(Layer::PtDefine, statics::power_is_creatures_you_control, "Kolaghan Forerunners's power is equal to the number of creatures you control.").lost_pt(0, 3),
        dash::HASTE,
    ],
    ways: &[
        dash::way(mana("{2}{R}"), "Dash {2}{R}"),
    ],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::KOLAGHAN_FORERUNNERS
};
