use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more artifacts and/or creatures you control are put into a graveyard from the battlefield, surveil 1" (CR 603.2c,
/// 603.10a, 701.25a): one trigger for all that went together, this one included; an artifact creature is one permanent.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
        |g, item| effects::surveil(g, item, 1),
        "Whenever one or more artifacts and/or creatures you control are put into a graveyard from the battlefield, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)",
    )
    .once_per_batch()],
    ..oracle::SEER_OF_STOLEN_SIGHT
};
