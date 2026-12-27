use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::you_mill::<2>, "At the beginning of your upkeep, mill two cards."),
        ability(
            cost("{1}{B}{G}").and(EXILE_THIS),
            effects::return_first_target_to_hand,
            "{1}{B}{G}, Exile this creature: Return target card from your graveyard to your hand.",
        )
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::NYX_WEAVER
};
