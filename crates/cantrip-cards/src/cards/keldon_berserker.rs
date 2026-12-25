use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS, you_control_no_untapped_lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets::<3, 0>,
        "Whenever this creature attacks, if you control no untapped lands, it gets +3/+0 until end of turn.",
    )
    .condition(you_control_no_untapped_lands)],
    ..oracle::KELDON_BERSERKER
};
