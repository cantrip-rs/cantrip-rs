use cantrip_api::*;
use cantrip_mechanics::{attractions, choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you roll a 4, you may tap or untap target artifact or creature." The target is chosen as the trigger goes on the
/// stack (CR 603.3d), and as it resolves its controller chooses Tap, Untap or Do nothing (`choose::may_tap_or_untap_target`,
/// CR 608.2d, 701.26); nothing if the target is gone (CR 608.2b).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION,
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a::<2>),
            effects::each_opponent_loses_life_you_gain_life::<1>,
            "Whenever you roll a 2, each opponent loses 1 life and you gain 1 life.",
        ),
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a::<4>),
            tap_or_untap,
            "Whenever you roll a 4, you may tap or untap target artifact or creature.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE]),
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a::<6>),
            effects::return_first_target_to_hand,
            "Whenever you roll a 6, return target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::DEE_KAY_FINDER_OF_THE_LOST
};
