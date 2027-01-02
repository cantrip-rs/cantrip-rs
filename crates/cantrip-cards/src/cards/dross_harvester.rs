use cantrip_api::*;
use cantrip_mechanics::{effects, protection, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Protection from white" (CR 702.16): a keyword of the card, through the shared protection helper.
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    // "At the beginning of your end step, you lose 4 life." (CR 513.1, 603.2) and "Whenever a creature dies, you gain 2 life." (CR
    // 700.4, 603.10a): the dies trigger matches any creature, this one included, as it last was on the battlefield.
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::you_lose_life::<4>,
            "At the beginning of your end step, you lose 4 life.",
        ),
        triggered(
            when(EventMask::ZONE_CHANGE, triggers::creature_dies),
            effects::gain_life_amount::<2>,
            "Whenever a creature dies, you gain 2 life.",
        ),
    ],
    ..oracle::DROSS_HARVESTER
};
