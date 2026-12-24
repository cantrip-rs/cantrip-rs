use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::target_creature_cant_be_blocked_this_turn,
        "{T}: Target creature can't be blocked this turn. Activate only during your turn, before attackers are declared.",
    )
    .targets(&[targets::CREATURE])
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::ZHUGE_JIN_WU_STRATEGIST
};
