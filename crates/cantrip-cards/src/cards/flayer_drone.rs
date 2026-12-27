use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another colorless creature you control enters, target opponent loses 1 life" (CR 603.6a, 119.3): the trigger's
/// target is the opponent (`targets::OPPONENT`), chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_colorless_creature_you_control_enters),
        effects::target_player_loses_life::<1>,
        "Whenever another colorless creature you control enters, target opponent loses 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::FLAYER_DRONE
};
