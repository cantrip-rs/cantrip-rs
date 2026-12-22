use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{G}: Add one mana of any color." A mana ability (CR 605.1a), paid with one green mana.
    abilities: &[mana_ability(cost("{G}"), add_any_color(1), "{G}: Add one mana of any color.")],
    ..oracle::OROCHI_LEAFCALLER
};
