use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}{B}"), effects::destroy_first_target, "{W}{B}: Destroy target creature blocking or blocked by Cromat.")
            .targets(&[targets::CREATURE_BLOCKING_OR_BLOCKED_BY_SOURCE]),
        ability(cost("{U}{R}"), effects::this_gains_flying, "{U}{R}: Cromat gains flying until end of turn."),
        ability(cost("{B}{G}"), regenerate::this_effect, "{B}{G}: Regenerate Cromat."),
        ability(cost("{R}{W}"), effects::this_gets::<1, 1>, "{R}{W}: Cromat gets +1/+1 until end of turn."),
        ability(cost("{G}{U}"), effects::put_this_on_top_of_library, "{G}{U}: Put Cromat on top of its owner's library."),
    ],
    ..oracle::CROMAT
};
