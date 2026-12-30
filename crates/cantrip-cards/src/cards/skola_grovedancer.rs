use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land card is put into your graveyard from anywhere, you gain 1 life." (CR 603.2, 109.5): each land card is its own
/// event (CR 603.2c), so a mill of two lands gains 2 life.
/// "{2}{G}: Mill a card. (Put the top card of your library into your graveyard.)" (CR 701.17a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            effects::gain_life_amount::<1>,
            "Whenever a land card is put into your graveyard from anywhere, you gain 1 life.",
        ),
        ability(cost("{2}{G}"), effects::you_mill::<1>, "{2}{G}: Mill a card. (Put the top card of your library into your graveyard.)"),
    ],
    ..oracle::SKOLA_GROVEDANCER
};
