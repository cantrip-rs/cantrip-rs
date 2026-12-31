use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you gained 3 or more life this turn, return this card from your graveyard to the
/// battlefield tapped." (CR 603.4, 119.3, 603.6): it works only from the graveyard, where "your" is the card's owner (CR 109.5),
/// and the life gained is every event of the turn's, whatever was lost beside it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::return_this_card_to_battlefield_tapped,
            "At the beginning of your end step, if you gained 3 or more life this turn, return this card from your graveyard to the battlefield tapped.",
        )
        .condition(history::you_gained_three_or_more_life_this_turn)
        // It returns this card from the graveyard, so it functions only there (CR 113.6b, 113.6m).
        .functions_in(IN_A_GRAVEYARD),
        ability(cost("{1}{B}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}{B}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::SILVERSMOTE_GHOUL
};
