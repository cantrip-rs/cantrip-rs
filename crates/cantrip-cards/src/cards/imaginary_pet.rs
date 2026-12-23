use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have a card in hand" as an intervening if (CR 603.4): checked when the upkeep trigger would trigger and again on
/// resolution. A hand of no cards means it does not trigger at all, so nothing is returned.
fn you_have_a_card_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    !cantrip_mechanics::you_have_no_cards_in_hand(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, if you have a card in hand, return this creature to its owner's hand." (CR 603.2, 603.4)
        triggered(triggers::YOUR_UPKEEP, effects::return_this_to_hand, "At the beginning of your upkeep, if you have a card in hand, return this creature to its owner's hand.")
            .condition(you_have_a_card_in_hand),
    ],
    ..oracle::IMAGINARY_PET
};
