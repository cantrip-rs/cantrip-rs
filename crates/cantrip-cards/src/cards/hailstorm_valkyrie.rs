use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{S}{S}"), effects::this_gets::<2, 2>, "{S}{S}: This creature gets +2/+2 until end of turn.")],
    ..oracle::HAILSTORM_VALKYRIE
};
