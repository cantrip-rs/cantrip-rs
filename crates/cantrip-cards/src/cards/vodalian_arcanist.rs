use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}. Spend this mana only to cast an instant or sorcery spell." (CR 106.6).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS), "{T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.")],
    ..oracle::VODALIAN_ARCANIST
};
