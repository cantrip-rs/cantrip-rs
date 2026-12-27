use cantrip_api::*;
use cantrip_mechanics::triggers::{A_NONLAND_CARD_IS_MILLED, THIS_ENTERS_OR_ATTACKS};
use cantrip_mechanics::{effects, rad, targets};
use cantrip_oracle as oracle;

// The nonland cards of one batch (one simultaneous mill) are one triggering of the second ability, and each adds one to its
// amount (`sums_per_subject`): X, the number of nonland cards milled this way (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            |g, _item| {
                rad::each_player_gets(g, 1);
                Ok(())
            },
            "Whenever this creature enters or attacks, each player gets a rad counter.",
        ),
        triggered(
            A_NONLAND_CARD_IS_MILLED,
            effects::plus_one_counter_on_each_target,
            "Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target creatures, where X is the number of nonland cards milled this way.",
        )
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
        .sums_per_subject()
        .counted_by_amount(),
    ],
    ..oracle::THE_WISE_MOTHMAN
};
