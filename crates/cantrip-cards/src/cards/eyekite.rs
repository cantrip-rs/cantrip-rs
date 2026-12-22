use cantrip_api::*;
use cantrip_mechanics::statics::itself_while_you_drew_two_or_more;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        static_ability(
        Layer::PtModify,
        itself_while_you_drew_two_or_more,
        plus_pt::<2, 0>,
        "This creature gets +2/+0 as long as you've drawn two or more cards this turn.",
    ),
    ],
    ..oracle::EYEKITE
};
