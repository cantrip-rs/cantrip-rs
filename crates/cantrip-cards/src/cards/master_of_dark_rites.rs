use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}, Sacrifice another creature: Add {B}{B}{B}. Spend this mana only to cast Vampire, Cleric, and/or Demon spells."
        // A mana ability (CR 605.1a); the sacrifice is paid with the activation (CR 602.2b). The mana's restriction is
        // CR 106.6: a spell with any of the three subtypes as it is cast.
        mana_ability(
            cost("{T}").and(sacrifice(1, targets::filters::another_creature)),
            add_n(Mana::B, 3).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Vampire, Subtype::Cleric, Subtype::Demon]))),
            "{T}, Sacrifice another creature: Add {B}{B}{B}. Spend this mana only to cast Vampire, Cleric, and/or Demon spells.",
        ),
    ],
    ..oracle::MASTER_OF_DARK_RITES
};
