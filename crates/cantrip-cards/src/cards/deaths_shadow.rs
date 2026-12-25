use cantrip_api::*;
use cantrip_mechanics::statics::{itself, minus_x_x_where_x_is_your_life_total};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        minus_x_x_where_x_is_your_life_total,
        "This creature gets -X/-X, where X is your life total.",
    )],
    ..oracle::DEATHS_SHADOW
};
