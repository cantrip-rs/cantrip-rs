use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_YOU_CONTROL_DIES};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies, you draw a card and you lose 1 life." The creature's death is a leaves-the-battlefield
/// trigger that looks back in time (CR 603.10a), so it counts the creatures you controlled as they died. The card, then the life,
/// as the sentence reads (CR 121.1, 119.3). Phyrexian Rager prints the same draw and loss.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        effects::draw_a_card_and_lose_1_life,
        "Whenever a creature you control dies, you draw a card and you lose 1 life.",
    )],
    ..oracle::DARK_PROPHECY
};
