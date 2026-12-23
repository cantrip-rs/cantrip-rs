use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, if there are three or more creature cards in your graveyard, you gain 5 life." (CR 603.4, 119.3): the
/// intervening "if" counts the creature cards in the controller's graveyard as the ability would trigger and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<5>,
        "When this creature enters, if there are three or more creature cards in your graveyard, you gain 5 life.",
    )
    .condition(three_or_more_creature_cards_in_your_graveyard)],
    ..oracle::WEBWEAVER_CHANGELING
};

fn three_or_more_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 3
}
