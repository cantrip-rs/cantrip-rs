use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{2}")
                    .and(TAP)
                    .and(discard_cards_at_random(1)),
                regenerate::target_effect,
                "{2}, {T}, Discard a card at random: Regenerate target creature.",
            )
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::DRACONIAN_CYLIX
};
