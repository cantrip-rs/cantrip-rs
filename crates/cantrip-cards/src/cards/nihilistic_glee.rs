use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{B}").and(discard_cards(1)),
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "{2}{B}, Discard a card: Target opponent loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{1}").and(life(2)),
            |g, item| effects::draw(g, item, 1),
            "Hellbent \u{2014} {1}, Pay 2 life: Draw a card. Activate only if you have no cards in hand.",
        )
        .condition(you_have_no_cards_in_hand),
    ],
    ..oracle::NIHILISTIC_GLEE
};
