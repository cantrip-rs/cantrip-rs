use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, put a +1/+1 counter on target creature." (CR 122.1a, 603.3d): the target is any creature.
        triggered(triggers::THIS_ENTERS, effects::plus_one_counters_on_target::<1>, "When this creature enters, put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
        // "Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard,
        // put a +1/+1 counter on target creature." The "if" is an intervening-if (CR 603.4), so `you_have_delirium` is checked both when
        // the trigger would fire and again on resolution.
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            effects::plus_one_counters_on_target::<1>,
            "Delirium \u{2014} At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE])
        .condition(you_have_delirium),
    ],
    ..oracle::OBSESSIVE_SKINNER
};
