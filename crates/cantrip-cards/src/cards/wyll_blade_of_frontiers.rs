use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "If you would roll one or more dice" (CR 614.1a, 706.6): this permanent's controller. The rest, one die more and the lowest
/// ignored, is `DiceRule`'s.
fn you_would_roll(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die),
        effects::plus_one_counter_on_this,
        "Whenever you roll one or more dice, put a +1/+1 counter on Wyll.",
    )
    .once_per_batch()],
    dice_rules: &[you_would_roll],
    ..oracle::WYLL_BLADE_OF_FRONTIERS
};
