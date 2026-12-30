use cantrip_api::*;
use cantrip_mechanics::{modified, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[static_ability(
        Layer::Ability,
        modified::itself_while_modified,
        statics::grant_delayed_ability,
        "As long as this creature is modified, it has \"{T}: Add {G}{G}.\" (Equipment, Auras you control, and counters are modifications.)",
    )],
    delayed: &[mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}.")],
    ..oracle::OROCHI_MERGE_KEEPER
};
