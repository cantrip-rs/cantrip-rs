use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, ferocious};
use cantrip_oracle as oracle;

/// "If you control another creature with power 4 or greater", asked of the ability's controller and source.
fn another_with_power_4_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    ferocious::you_control_another(q, asker.controller, asker.source)
}

/// "When this creature enters, if you control another creature with power 4 or greater, this creature deals 2 damage to each
/// opponent." An intervening "if" (CR 603.4): asked as the creature enters and again as the ability resolves, the other creature
/// counted at both times. Reach comes from the card's keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_each_opponent_n::<2>,
        "When this creature enters, if you control another creature with power 4 or greater, this creature deals 2 damage to each opponent.",
    )
    .condition(another_with_power_4_or_greater)],
    ..oracle::TURRET_OGRE
};
