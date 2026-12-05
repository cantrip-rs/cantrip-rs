use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{U}, {T}"), effects::untap_targets, "{U}, {T}: Untap target legendary permanent.")
            .targets(&[targets::LEGENDARY_PERMANENT]),
    ],
    ..oracle::MINAMO_SCHOOL_AT_WATERS_EDGE
};
