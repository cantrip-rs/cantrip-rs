use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, create two 1/1 white Mouse creature tokens" (CR 603.6a, 111.1). Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| tokens::create(g, item.controller, &tokens::MOUSE, 2).map(|_| ()),
            "When this Vehicle enters, create two 1/1 white Mouse creature tokens.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::ENCHANTED_CARRIAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::MOUSE];
