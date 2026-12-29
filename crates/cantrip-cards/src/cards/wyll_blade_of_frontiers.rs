use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die),
        effects::plus_one_counter_on_this,
        "Whenever you roll one or more dice, put a +1/+1 counter on Wyll.",
    )
    .once_per_batch()],
    dice_rules: &[replacements::you_would_roll],
    ..oracle::WYLL_BLADE_OF_FRONTIERS
};
