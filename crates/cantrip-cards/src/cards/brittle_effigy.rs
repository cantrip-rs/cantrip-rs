use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}").and(TAP).and(EXILE_THIS), effects::exile_first_target, "{4}, {T}, Exile this artifact: Exile target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::BRITTLE_EFFIGY
};
