use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature gains shroud until end of turn" (CR 702.18a, 611.2a): the shared `this_gains_shroud`, on itself.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(cost("{U}"), effects::this_gains_shroud, "{U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)"),
    ],
    ..oracle::SIGHTED_CASTE_SORCERER
};
