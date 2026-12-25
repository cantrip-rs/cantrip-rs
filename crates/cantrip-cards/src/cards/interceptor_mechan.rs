use cantrip_api::*;
use cantrip_mechanics::effects::{plus_one_counter_on_this, return_first_target_to_hand};
use cantrip_mechanics::history;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_END_STEP};
use cantrip_oracle as oracle;

/// Flying is in the content JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            return_first_target_to_hand,
            "When this creature enters, return target artifact or creature card from your graveyard to your hand.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        // "Void" (CR 207.2c, 603.4): an intervening "if", checked as the end step begins and again as the ability resolves.
        triggered(
            YOUR_END_STEP,
            plus_one_counter_on_this,
            "Void \u{2014} At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature.",
        )
        .condition(|q, _| history::void(q)),
    ],
    ..oracle::INTERCEPTOR_MECHAN
};
