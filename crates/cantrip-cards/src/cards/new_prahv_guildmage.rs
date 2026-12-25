use cantrip_api::*;
use cantrip_mechanics::{detain, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}{U}"), effects::first_target_gains_flying, "{W}{U}: Target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(
            cost("{3}{W}{U}"),
            detain::detain_targets,
            "{3}{W}{U}: Detain target nonland permanent an opponent controls.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::NEW_PRAHV_GUILDMAGE
};
