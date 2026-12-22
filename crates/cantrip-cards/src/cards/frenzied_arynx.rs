use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{R}{G}"), effects::this_gets::<3, 0>, "{4}{R}{G}: This creature gets +3/+0 until end of turn.")],
    ..oracle::FRENZIED_ARYNX
};
