use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add three mana of any one color. Spend this mana only to cast creature spells." (CR 605.1a, 106.6): the mana is restricted
/// to creature spells, and the color is chosen when the ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(3).only_for(ManaRestriction::CREATURE_SPELLS),
        "{T}: Add three mana of any one color. Spend this mana only to cast creature spells.",
    )],
    ..oracle::SOMBERWALD_SAGE
};
