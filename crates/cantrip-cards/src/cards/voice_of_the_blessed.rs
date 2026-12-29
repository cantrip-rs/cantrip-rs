use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life" (CR 603.2c): once for each life-gain event. "As long as this creature has four (ten) or more +1/+1
/// counters on it" (CR 122.1, 604.1, 613.1f): only +1/+1 counters, followed as they come and go.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_GAIN_LIFE, effects::plus_one_counter_on_this, "Whenever you gain life, put a +1/+1 counter on this creature.")],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::itself_with_plus_one_counters::<4>,
            statics::have_flying_and_vigilance,
            "As long as this creature has four or more +1/+1 counters on it, it has flying and vigilance.",
        ),
        static_ability(
            Layer::Ability,
            statics::itself_with_plus_one_counters::<10>,
            statics::have_indestructible,
            "As long as this creature has ten or more +1/+1 counters on it, it has indestructible.",
        ),
    ],
    ..oracle::VOICE_OF_THE_BLESSED
};
