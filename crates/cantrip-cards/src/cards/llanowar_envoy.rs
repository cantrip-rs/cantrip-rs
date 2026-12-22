use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}{G}: Add one mana of any color." A mana ability (CR 605.1a), paid with the {G} and {1} its cost names.
    abilities: &[mana_ability(cost("{1}{G}"), add_any_color(1), "{1}{G}: Add one mana of any color.")],
    ..oracle::LLANOWAR_ENVOY
};
