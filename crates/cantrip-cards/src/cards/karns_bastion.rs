use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP), effects::proliferate, "{4}, {T}: Proliferate."),
    ],
    ..oracle::KARNS_BASTION
};
