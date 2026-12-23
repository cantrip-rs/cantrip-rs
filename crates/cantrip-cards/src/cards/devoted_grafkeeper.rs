use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::DEPARTED_SOULKEEPER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<2>, "When this creature enters, mill two cards."),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_from_your_graveyard),
            effects::tap_targets,
            "Whenever you cast a spell from your graveyard, tap target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ways: &[disturb::way(cost("{1}{W}{U}"), "Disturb {1}{W}{U}")],
    back: Some(&BACK),
    ..oracle::DEVOTED_GRAFKEEPER
};
