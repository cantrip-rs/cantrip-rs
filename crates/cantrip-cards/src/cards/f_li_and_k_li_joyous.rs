use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_n(Mana::R, 2).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Dwarf, Subtype::Equipment, Subtype::Saga]))),
        "{T}: Add {R}{R}. Spend this mana only to cast Dwarf, Equipment, and Saga spells.",
    )],
    ..oracle::F_LI_AND_K_LI_JOYOUS
};
