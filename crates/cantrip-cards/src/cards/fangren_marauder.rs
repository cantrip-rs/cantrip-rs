use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GainLife", "gain 5 life?", "", "Gain 5 life", "Don't gain life").amount(5);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::of_types_dies::<{ triggers::types::ARTIFACT }>),
        |g, item| effects::may_gain_life(g, item, &ASK, 5),
        "Whenever an artifact is put into a graveyard from the battlefield, you may gain 5 life.",
    )],
    ..oracle::FANGREN_MARAUDER
};
