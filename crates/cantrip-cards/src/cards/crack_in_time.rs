use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            triggers::THIS_ENTERS_OR_YOUR_FIRST_MAIN_PHASE,
            exile_target_until_leaves_effect,
            "When this enchantment enters and at the beginning of your first main phase, exile target creature an opponent controls until this enchantment leaves the battlefield.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::CRACK_IN_TIME
};
