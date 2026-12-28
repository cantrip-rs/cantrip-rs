use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Healing Tears — At the beginning of your end step, return target creature card with mana value X or less from your graveyard to the
/// battlefield, where X is the amount of life you gained this turn." (CR 603.3d, 608.2b): the life gained, whatever was also lost, as
/// the target is chosen and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::return_first_target_to_battlefield,
        "Healing Tears \u{2014} At the beginning of your end step, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.",
    )
    .targets(&[target(targets::creature_card_in_your_graveyard_up_to_life_gained_this_turn)])],
    ..oracle::CELESTINE_THE_LIVING_SAINT
};
