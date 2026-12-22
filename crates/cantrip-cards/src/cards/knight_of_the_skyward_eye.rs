use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}"), effects::this_gets::<3, 3>, "{3}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.").once_each_turn()],
    ..oracle::KNIGHT_OF_THE_SKYWARD_EYE
};
