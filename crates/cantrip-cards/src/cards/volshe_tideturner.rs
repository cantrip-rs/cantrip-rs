use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::U).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS_OR_KICKED_SPELLS),
        "{T}: Add {U}. Spend this mana only to cast an instant or sorcery spell or a kicked spell.",
    )],
    ..oracle::VOLSHE_TIDETURNER
};
