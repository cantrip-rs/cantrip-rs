use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{S}"), effects::this_gets_and_gains_menace::<1, 0>, "{1}{S}: This creature gets +1/+0 and gains menace until end of turn.")],
    ..oracle::GRIM_DRAUGR
};
