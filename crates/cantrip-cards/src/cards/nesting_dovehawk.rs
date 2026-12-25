use cantrip_api::*;
use cantrip_mechanics::{effects, populate, triggers};
use cantrip_oracle as oracle;

/// The counter ability triggers once for each creature token that enters (CR 603.2c), those that enter together among them.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            populate::populate,
            "At the beginning of combat on your turn, populate. (Create a token that's a copy of a creature token you control.)",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_token_you_control_enters),
            effects::plus_one_counter_on_this,
            "Whenever a creature token you control enters, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::NESTING_DOVEHAWK
};
