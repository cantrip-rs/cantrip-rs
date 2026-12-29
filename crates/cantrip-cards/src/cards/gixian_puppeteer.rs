use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target creature card with mana value 3 or less from your graveyard" (CR 115.1, 202.3, 400.7e): neither this card
/// nor the card it became as it died.
fn another_small_creature_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::another_card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Creature], 3)
}

/// "Whenever you draw your second card each turn, each opponent loses 2 life and you gain 2 life." (CR 121.1, 603.2): any
/// turn's second card. "When this creature dies, return another target creature card ..." (CR 700.4).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            effects::each_opponent_loses_life_you_gain_life::<2>,
            "Whenever you draw your second card each turn, each opponent loses 2 life and you gain 2 life.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::return_first_target_to_battlefield,
            "When this creature dies, return another target creature card with mana value 3 or less from your graveyard to the battlefield.",
        )
        .targets(&[target(another_small_creature_card)]),
    ],
    ..oracle::GIXIAN_PUPPETEER
};
