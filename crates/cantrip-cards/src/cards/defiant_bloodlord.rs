use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::target_opponent_loses_that_much_life, "Whenever you gain life, target opponent loses that much life.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::DEFIANT_BLOODLORD
};
