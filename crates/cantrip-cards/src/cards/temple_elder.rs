use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::gain_life_amount::<1>, "{T}: You gain 1 life. Activate only during your turn, before attackers are declared.")
        .condition(combat::during_your_turn_before_attackers)],
    ..oracle::TEMPLE_ELDER
};
