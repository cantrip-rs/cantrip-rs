use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Sacrifice this creature: Add one mana of any color." A mana ability (CR 605.1a): the color is one of the five colors (CR 106.1a), chosen as it resolves.
    abilities: &[mana_ability(SACRIFICE_THIS, add_any_color(1), "Sacrifice this creature: Add one mana of any color.")],
    ..oracle::WILD_CANTOR
};
