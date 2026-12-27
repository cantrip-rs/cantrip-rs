use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::greater_power_cant_block_this],
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        effects::return_first_target_to_hand,
        "{1}{W}, {T}: Return another target creature you control to its owner's hand. Activate only during your turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])
    .timing(Timing::OwnTurn)],
    ..oracle::PREHISTORIC_PET
};
