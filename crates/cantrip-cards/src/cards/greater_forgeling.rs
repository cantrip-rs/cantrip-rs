use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}"), effects::this_gets::<3, -3>, "{1}{R}: This creature gets +3/-3 until end of turn.")],
    ..oracle::GREATER_FORGELING
};
