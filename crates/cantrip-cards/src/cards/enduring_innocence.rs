use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever one or more other creatures you control with power 2 or less enter" (CR 603.2c): one trigger for the
        // batch that entered together, which the subjects of the matching events make up.
        triggered(when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_you_control_with_power_between_enters::<{ i32::MIN }, 2>), |g, item| cantrip_mechanics::effects::draw(g, item, 1), "Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn.")
            .triggers_each_turn(1)
            .once_per_batch(),
        triggered(when(EventMask::ZONE_CHANGE, cantrip_mechanics::enduring::dies_as_a_creature), cantrip_mechanics::enduring::return_as_enchantment, "When Enduring Innocence dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)"),
    ],
    ..oracle::ENDURING_INNOCENCE
};
