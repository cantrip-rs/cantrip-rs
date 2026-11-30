use cantrip_api::*;
use cantrip_mechanics::devotion;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// Indestructible is the content's keyword. The God's abilities work on the battlefield whether or not it is a creature (its
/// rulings): "another creature" is any creature but Purphoros itself (CR 603.6a).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Red as u8 }, 5>("As long as your devotion to red is less than five, Purphoros isn't a creature.")],
    abilities: &[
        triggered(ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::damage_each_opponent_n::<2>, "Whenever another creature you control enters, Purphoros deals 2 damage to each opponent."),
        ability(cost("{2}{R}"), effects::creatures_you_control_get::<1, 0>, "{2}{R}: Creatures you control get +1/+0 until end of turn."),
    ],
    ..oracle::PURPHOROS_GOD_OF_THE_FORGE
};
