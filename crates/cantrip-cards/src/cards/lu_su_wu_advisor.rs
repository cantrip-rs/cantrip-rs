use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::draw_a_card,
        "{T}: Draw a card. Activate only during your turn, before attackers are declared.",
    )
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::LU_SU_WU_ADVISOR
};
