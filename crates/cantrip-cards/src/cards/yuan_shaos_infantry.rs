use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks alone, this creature can't be blocked this combat." (CR 506.5, 509.1b, 611.2a). The trigger is
/// this creature's own attack when it is the only creature declared as an attacker (`triggers::THIS_ATTACKS_ALONE`). The effect
/// lasts until the end of combat, not the turn (`effects::this_cant_be_blocked_this_combat`, shared with Canal Courier and Ma Chao).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_ALONE,
        effects::this_cant_be_blocked_this_combat,
        "Whenever this creature attacks alone, this creature can't be blocked this combat.",
    )],
    ..oracle::YUAN_SHAOS_INFANTRY
};
