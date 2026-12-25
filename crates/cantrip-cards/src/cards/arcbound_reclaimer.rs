use cantrip_api::*;
use cantrip_mechanics::{effects, modular, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[
        ability(
            remove_counters(CounterKind::PlusOne, 1),
            effects::put_first_target_on_top_of_library,
            "Remove a +1/+1 counter from this creature: Put target artifact card from your graveyard on top of your library.",
        )
        .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_RECLAIMER
};
