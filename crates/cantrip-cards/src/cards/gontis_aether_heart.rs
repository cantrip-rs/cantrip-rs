use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ card_types(&[CardType::Artifact]) }>),
            effects::you_get_energy::<2>,
            "Whenever Gonti's Aether Heart or another artifact you control enters, you get {E}{E}.",
        ),
        ability(energy(8).and(EXILE_THIS), effects::take_an_extra_turn, "Pay eight {E}, Exile Gonti's Aether Heart: Take an extra turn after this one."),
    ],
    ..oracle::GONTIS_AETHER_HEART
};
