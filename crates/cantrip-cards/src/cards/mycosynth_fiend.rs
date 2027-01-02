use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_one_per_opposing_poison,
        "This creature gets +1/+1 for each poison counter your opponents have.",
    )],
    ..oracle::MYCOSYNTH_FIEND
};
