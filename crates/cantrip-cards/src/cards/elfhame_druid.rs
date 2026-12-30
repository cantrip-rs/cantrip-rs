use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        mana_ability(TAP, add_n(Mana::G, 2).only_for(ManaRestriction::KickedSpells), "{T}: Add {G}{G}. Spend this mana only to cast kicked spells."),
    ],
    ..oracle::ELFHAME_DRUID
};
