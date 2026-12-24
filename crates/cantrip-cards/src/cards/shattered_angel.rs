use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GainLife", "gain 3 life?", "", "Gain 3 life", "Don't gain life").amount(3);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, |q, me, event| triggers::opponents_land_entering(q, me, event).and(Fired::PLAIN)),
        |g, item| effects::may_gain_life(g, item, &ASK, 3),
        "Whenever a land an opponent controls enters, you may gain 3 life.",
    )],
    ..oracle::SHATTERED_ANGEL
};
