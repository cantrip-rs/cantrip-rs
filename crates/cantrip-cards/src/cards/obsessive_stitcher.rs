use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{T}"), effects::loot, "{T}: Draw a card, then discard a card."),
        ability(
            cost("{2}{U}{B}").and(TAP).and(SACRIFICE_THIS),
            effects::return_first_target_to_battlefield,
            "{2}{U}{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::OBSESSIVE_STITCHER
};
