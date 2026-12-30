use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}: This creature gets +1/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), effects::this_gets::<1, -1>, "{2}: This creature gets +1/-1 until end of turn.")],
    ..oracle::RETRIEVAL_AGENT
};
