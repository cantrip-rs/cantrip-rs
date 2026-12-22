use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{S}"), effects::this_gains_first_strike, "{S}: This creature gains first strike until end of turn.")],
    ..oracle::BOREAL_GRIFFIN
};
