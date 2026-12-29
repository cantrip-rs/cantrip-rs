use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The discard triggers from wherever the card ends up (CR 113.6k).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::two_plus_one_counters_on_this, "Whenever you gain life, put two +1/+1 counters on Titanbones."),
        triggered(triggers::YOU_DISCARD_THIS, |g, item| effects::gain_life(g, item, 3), "When you discard this card, you gain 3 life.")
            .functions_in(WHERE_A_DISCARD_ENDS),
    ],
    ..oracle::TITANBONES_TOWERING_HEART
};
