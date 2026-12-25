use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you have four or more creature cards in your graveyard" (CR 603.4): asked of the ability's controller as it triggers and
/// again as it resolves; tokens are not cards (CR 111.6).
fn four_or_more_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::may_return_first_target_to_hand, "When this creature enters, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand.")
            .condition(four_or_more_creature_cards_in_your_graveyard)
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::PIT_KEEPER
};
