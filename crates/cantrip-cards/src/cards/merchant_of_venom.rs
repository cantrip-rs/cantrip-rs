use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a creature of their choice." (CR 701.21a, 101.4): see Slum Reaper's
/// effect; the Merchant itself is among its controller's creatures, as it is on the battlefield when the trigger resolves.
///
/// "Whenever a player sacrifices a permanent, put a +1/+1 counter on this creature." (CR 603.2, 701.21a, 122.1.) Every player's
/// sacrifice counts, the Merchant's controller's included, and the counter is not optional.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::each_player_sacrifices_creatures::<1>,
            "When this creature enters, each player sacrifices a creature of their choice.",
        ),
        triggered(
            triggers::A_PLAYER_SACRIFICES_A_PERMANENT,
            effects::plus_one_counter_on_this,
            "Whenever a player sacrifices a permanent, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::MERCHANT_OF_VENOM
};
