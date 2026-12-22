use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{3}")),
    abilities: &[
        triggers::SQUAD,
        triggered(when_asked(EventMask::ZONE_CHANGE, triggers::creature_token_you_control_enters), effects::plus_one_counter_on_that_permanent, "Whenever a creature token you control enters, put a +1/+1 counter on it."),
    ],
    ..oracle::SECURITRON_SQUADRON
};
