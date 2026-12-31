use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Deathtouch is a core keyword. "Curse of the Walking Pox \u{2014} Whenever you cast a spell from anywhere other than your hand,
/// return this card from your graveyard to the battlefield tapped." (CR 113.6k, 603.2): it triggers only from the graveyard,
/// whose owner is "you" (CR 109.4); a card that has left the graveyard is a new object and stays where it is (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        effects::return_this_card_to_battlefield_tapped,
        "Curse of the Walking Pox \u{2014} Whenever you cast a spell from anywhere other than your hand, return this card from your graveyard to the battlefield tapped.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::POXWALKERS
};
