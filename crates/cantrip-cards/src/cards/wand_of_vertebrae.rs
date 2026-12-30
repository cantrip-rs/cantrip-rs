use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::you_mill::<1>, "{T}: Mill a card."),
        ability(
            cost("{2}").and(TAP).and(EXILE_THIS),
            library::shuffle_chosen_targets_into_your_library,
            "{2}, {T}, Exile this artifact: Shuffle up to five target cards from your graveyard into your library.",
        )
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD.between(0, 5)]),
    ],
    ..oracle::WAND_OF_VERTEBRAE
};
