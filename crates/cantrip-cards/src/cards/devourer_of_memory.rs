use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever one or more cards are put into your graveyard from your library, this creature gets +1/+1 until end of turn and
        // can't be blocked this turn." (CR 603.2c, 611.2a): one trigger for the cards that arrive together.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::cards_put_into_your_graveyard_from_your_library),
            effects::this_gets_and_cant_be_blocked_this_turn::<1, 1>,
            "Whenever one or more cards are put into your graveyard from your library, this creature gets +1/+1 until end of turn and can't be blocked this turn.",
        )
        .once_per_batch(),
        // "{1}{U}{B}: Mill a card." (CR 701.17a)
        ability(cost("{1}{U}{B}"), effects::you_mill::<1>, "{1}{U}{B}: Mill a card."),
    ],
    ..oracle::DEVOURER_OF_MEMORY
};
