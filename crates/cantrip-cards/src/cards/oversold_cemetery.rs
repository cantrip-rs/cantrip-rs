use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you have four or more creature cards in your graveyard" (CR 603.4): an intervening if, asked as the upkeep begins and
/// again as the ability resolves.
fn four_creature_cards(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::may_return_first_target_to_hand, "At the beginning of your upkeep, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand.")
        .condition(four_creature_cards)
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::OVERSOLD_CEMETERY
};
