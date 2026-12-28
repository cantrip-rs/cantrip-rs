use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "Whenever a Samurai or Warrior you control attacks alone, it gains lifelink until end of turn.",
        ),
        ability(
            SACRIFICE_THIS,
            effects::target_creature_gains_indestructible,
            "Sacrifice this creature: Another target creature you control gains indestructible until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SELFLESS_SAMURAI
};
