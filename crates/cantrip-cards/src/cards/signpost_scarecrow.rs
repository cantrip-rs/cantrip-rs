use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{2}: Add one mana of any color." A mana ability (CR 605.1a). Vigilance comes from the JSON.
    abilities: &[mana_ability(cost("{2}"), add_any_color(1), "{2}: Add one mana of any color.")],
    ..oracle::SIGNPOST_SCARECROW
};
