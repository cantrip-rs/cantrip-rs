use cantrip_api::*;
use cantrip_mechanics::triggers::{PROWESS, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        PROWESS,
        triggered(
            THIS_ENTERS,
            effects::tap_target_while_you_control_source,
            "When Ty Lee enters, tap up to one target creature. It doesn't untap during its controller's untap step for as long as you control Ty Lee.",
        )
        .targets(&[targets::CREATURE.optional()]),
    ],
    ..oracle::TY_LEE_CHI_BLOCKER
};
