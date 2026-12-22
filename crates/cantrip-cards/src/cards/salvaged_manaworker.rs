use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}: Add one mana of any color. Activate only once each turn." Shared with the other one-for-any-color cards (CR 605.1a).
    abilities: &[mana::ONE_FOR_ANY_COLOR_ONCE_EACH_TURN],
    ..oracle::SALVAGED_MANAWORKER
};
