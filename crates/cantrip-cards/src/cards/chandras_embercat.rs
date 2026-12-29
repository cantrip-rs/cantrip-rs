use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Chandra is a planeswalker type (CR 205.3j), so a spell with it is a Chandra planeswalker spell.
        mana_ability(
            TAP,
            add(Mana::R).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Elemental, Subtype::Chandra]))),
            "{T}: Add {R}. Spend this mana only to cast an Elemental spell or a Chandra planeswalker spell.",
        ),
    ],
    ..oracle::CHANDRAS_EMBERCAT
};
