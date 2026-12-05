use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or activate abilities of
/// colorless Eldrazi." (CR 106.6): a spell colorless as it is on the stack, an ability of a permanent colorless as the
/// ability is activated (CR 105.2c) - a devoid Eldrazi or a colorless changeling counts, a colored Eldrazi does not; and
/// "abilities of colorless Eldrazi" are those of Eldrazi permanents (CR 109.2; its ruling: not an Eldrazi card's ability
/// in another zone). "Eldrazi" is read through this land's text (CR 612) by the engine as the mana is added.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_n(Mana::C, 2).only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Eldrazi).colorless().or_abilities_of_permanents())),
            "{T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or activate abilities of colorless Eldrazi.",
        ),
    ],
    ..oracle::ELDRAZI_TEMPLE
};
