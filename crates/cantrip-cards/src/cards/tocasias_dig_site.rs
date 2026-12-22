use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{3}").and(TAP), |g, item| effects::surveil(g, item, 1), "{3}, {T}: Surveil 1."),
    ],
    ..oracle::TOCASIAS_DIG_SITE
};
