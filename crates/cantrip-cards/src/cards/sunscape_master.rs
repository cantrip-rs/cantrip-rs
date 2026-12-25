use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{G}{G}, {T}: Creatures you control get +2/+2 until end of turn." (CR 611.2a).
        ability(cost("{G}{G}, {T}"), effects::creatures_you_control_get::<2, 2>, "{G}{G}, {T}: Creatures you control get +2/+2 until end of turn."),
        // "{U}{U}, {T}: Return target creature to its owner's hand." (CR 400.3, 602.2).
        ability(cost("{U}{U}, {T}"), effects::return_first_target_to_hand, "{U}{U}, {T}: Return target creature to its owner's hand.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SUNSCAPE_MASTER
};
