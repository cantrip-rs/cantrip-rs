use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of the end step, sacrifice this creature." Every end step, any player's (CR 513.1, 603.2); a
        // Spark Elemental cast with flash in an end step stays until the next one (CR 603.2b: the step has begun).
        triggered(EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature."),
    ],
    ..oracle::SPARK_ELEMENTAL
};
