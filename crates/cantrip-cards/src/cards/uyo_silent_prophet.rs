use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{2}, Return two lands you control to their owner's hand" is a cost (CR 118.1, 602.1a), as on Multani, Yavimaya's Avatar.
        ability(
            cost("{2}").and(Cost::return_to_hand(2, targets::filters::land)),
            copy::copy_target_spell,
            "{2}, Return two lands you control to their owner's hand: Copy target instant or sorcery spell. You may choose new targets for the copy.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL]),
    ],
    ..oracle::UYO_SILENT_PROPHET
};
