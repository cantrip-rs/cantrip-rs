use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            fight::first_target_fights_second,
            "When Yoshimaru enters, another target creature you control fights up to one target creature an opponent controls.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS.optional()]),
        ability(cost("{6}"), effects::plus_one_counter_on_target, "{6}: Put a +1/+1 counter on target nonlegendary creature.")
            .targets(&[targets::NONLEGENDARY_CREATURE]),
    ],
    ..oracle::YOSHIMARU_SCRAPPY_STRAY
};
