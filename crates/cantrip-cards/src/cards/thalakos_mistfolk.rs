use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), effects::put_this_on_top_of_library, "{U}: Put this creature on top of its owner's library.")],
    ..oracle::THALAKOS_MISTFOLK
};
