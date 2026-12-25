use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER, ability(cost("{U}{U}"), effects::this_phases_out, "{U}{U}: This creature phases out.")],
    ..oracle::TEFERIS_HONOR_GUARD
};
