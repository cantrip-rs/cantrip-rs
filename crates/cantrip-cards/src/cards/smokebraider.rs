use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or activate abilities of
/// Elementals." (CR 605.1a, 106.6): each mana carries the restriction. It pays for casting a spell that is an Elemental on the
/// stack, any cost of it (its ruling: evoke and additional costs), or for an ability of an Elemental permanent - never of a
/// card elsewhere (its ruling). "Elemental" is read through this card's words (CR 612).
fn add_two_for_elementals(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let elemental = g.words(asker.source).subtype(Subtype::Elemental);
    let restriction = ManaRestriction::Subtypes(SubtypeSpells::of(elemental).or_abilities_of_permanents());
    g.add_mana_in_any_combination_with(asker, ColorSet(0b11111), 2, Some(restriction), ManaLasts::Step)
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_two_for_elementals)
            .yields_any(2)
            .only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Elemental).or_abilities_of_permanents())),
        "{T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or activate abilities of Elementals.",
    )],
    ..oracle::SMOKEBRAIDER
};
