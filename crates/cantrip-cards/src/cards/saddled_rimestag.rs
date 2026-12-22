use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_another_creature_entered_this_turn,
        statics::plus_pt::<2, 2>,
        "This creature gets +2/+2 as long as you had another creature enter the battlefield under your control this turn.",
    )],
    ..oracle::SADDLED_RIMESTAG
};
