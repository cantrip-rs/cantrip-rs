use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Warrior your team controls enters, put a +1/+1 counter on this creature" (CR 603.6a): a permanent other than
/// this one that you control enters with the Warrior creature type, a token too. "Your team" is you alone: the game has no teams.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Warrior) }>),
        plus_one_counter_on_this,
        "Whenever another Warrior your team controls enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::DECORATED_CHAMPION
};
