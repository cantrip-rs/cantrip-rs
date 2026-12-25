use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOU_DRAW_YOUR_SECOND_CARD};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, you may put a land card from your hand onto the battlefield tapped" (CR 121.2,
/// 603.2, 608.2d): the land is chosen from the hand as the ability resolves; a third card drawn does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DRAW_YOUR_SECOND_CARD,
        effects::may_put_a_land_from_hand_tapped,
        "Whenever you draw your second card each turn, you may put a land card from your hand onto the battlefield tapped.",
    )],
    ..oracle::ON_THE_TRAIL
};
