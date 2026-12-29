use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.between(2, 2)], effects::exile_targets),
    ..oracle::INTO_THE_CORE
};
