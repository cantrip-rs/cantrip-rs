use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When you draw your third card in a turn, return this card from your graveyard to the battlefield tapped." (CR 603.6,
/// 121.1): any player's turn, and it returns the card from the graveyard, so it triggers only while there (CR 113.6m).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_YOUR_THIRD_CARD,
        effects::return_this_card_to_battlefield_tapped,
        "When you draw your third card in a turn, return this card from your graveyard to the battlefield tapped.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SNEAKY_SNACKER
};
