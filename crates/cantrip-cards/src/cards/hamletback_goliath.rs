use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power." (CR 603.6a):
/// any player's creature, and not the Goliath itself entering. The creature that entered is the trigger's subject, whose power X is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_ENTERS,
        effects::may_put_counters_for_that_creatures_power_on_this,
        "Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power.",
    )],
    ..oracle::HAMLETBACK_GOLIATH
};
