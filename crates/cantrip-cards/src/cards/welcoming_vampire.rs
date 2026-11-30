use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once
/// each turn." The creatures of one batch that entered together trigger it once (CR 603.2c), each judged by its power as it
/// entered (CR 603.6a, the rulings), and it triggers no more than once in a turn for this object.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_you_control_with_power_between_enters::<{ i32::MIN }, 2>),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)
    .once_per_batch()],
    ..oracle::WELCOMING_VAMPIRE
};
