//! Dethrone (CR 702.105a), a triggered ability: "Whenever this creature attacks the player with the most life or tied for
//! most life, put a +1/+1 counter on this creature." Each instance triggers separately (CR 702.105b). Enraged Revolutionary,
//! Grenzo's Cutthroat and Marchesa's Emissary print it.
//!
//! A card with dethrone lists `TRIGGER` among its `abilities`. Its condition is
//! `triggers::this_attacks_the_player_with_the_most_life`, which Preacher of the Schism's first ability shares.

use crate::effects::plus_one_counter_on_this;
use crate::statics;
use crate::triggers::this_attacks_the_player_with_the_most_life;
use cantrip_api::*;

/// "Other creatures you control have dethrone." (CR 613.1f, 702.105b): the card's delayed ability 0, the `TRIGGER` below,
/// granted to each other creature its controller controls (`statics::grant_delayed_ability`), each instance triggering
/// separately. Marchesa, the Black Rose prints it; a card lists `delayed: &[TRIGGER]` first beside it.
pub const OTHER_CREATURES_HAVE: StaticDef = static_ability(
    Layer::Ability,
    statics::other_creatures_you_control,
    statics::grant_delayed_ability,
    "Other creatures you control have dethrone.",
);

pub const TRIGGER: AbilityDef = triggered(
    when_asked(EventMask::ATTACKS, this_attacks_the_player_with_the_most_life),
    plus_one_counter_on_this,
    "Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)",
);
