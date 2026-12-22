use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{S}{S}"), effects::this_gains_shroud, "{S}{S}: This creature gains shroud until end of turn.")],
    ..oracle::FROST_RAPTOR
};
