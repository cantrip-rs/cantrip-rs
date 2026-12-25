use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever another creature enters, untap this creature." (CR 603.2, 701.26b): any player's creature, and not this one entering
/// (CR 603.6a); the untap is not a choice ("you may" is not printed), and a noncreature permanent entering does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ANOTHER_CREATURE_ENTERS, effects::untap_self, "Whenever another creature enters, untap this creature.")],
    ..oracle::MIDNIGHT_GUARD
};
