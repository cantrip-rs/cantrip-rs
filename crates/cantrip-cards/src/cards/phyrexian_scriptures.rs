use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::plus_one_counter_on_target_that_becomes_an_artifact, "I \u{2014} Put a +1/+1 counter on up to one target creature. That creature becomes an artifact in addition to its other types.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(2, effects::destroy_all_creatures_not_of_type::<{ CardType::Artifact as u8 }>, "II \u{2014} Destroy all nonartifact creatures."),
        chapter(3, effects::exile_all_opponents_graveyards, "III \u{2014} Exile all opponents' graveyards."),
    ],
    ..oracle::PHYREXIAN_SCRIPTURES
};
