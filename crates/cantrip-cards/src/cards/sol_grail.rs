use cantrip_api::*;
use cantrip_mechanics::lands::TAP_FOR_THE_CHOSEN_COLOR;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "As this artifact enters, choose a color" (CR 614.12a), then "{T}: Add one mana of the chosen color" (CR 605.1a): the color
/// is kept on the permanent (CR 607.2d).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::aura_enters_choosing_a_color),
    abilities: &[TAP_FOR_THE_CHOSEN_COLOR],
    ..oracle::SOL_GRAIL
};
