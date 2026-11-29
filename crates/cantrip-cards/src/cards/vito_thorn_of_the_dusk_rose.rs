use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::target_opponent_loses_that_much_life, "Whenever you gain life, target opponent loses that much life.")
            .targets(&[targets::OPPONENT]),
        ability(
            cost("{3}{B}{B}"),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "{3}{B}{B}: Creatures you control gain lifelink until end of turn.",
        ),
    ],
    ..oracle::VITO_THORN_OF_THE_DUSK_ROSE
};
