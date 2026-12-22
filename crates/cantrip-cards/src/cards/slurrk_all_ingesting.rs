use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Slurrk, All-Ingesting: "Slurrk enters with five +1/+1 counters on it" (CR 614.1c), and "Whenever Slurrk or another creature you
/// control dies, if it had a +1/+1 counter on it" (CR 603.10a, 603.4), the trigger `creature_you_control_with_a_plus_one_counter_dies`
/// (which fires on Slurrk itself too). Partner is characteristics only, as for Rograkh, Son of Rohgahh (CR 702.124a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_a_plus_one_counter_dies),
        effects::plus_one_counter_on_each_creature_you_control_with_one,
        "Whenever Slurrk or another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on each creature you control that has a +1/+1 counter on it.",
    )],
    enters: Some(effects::enters_with_plus_one_counters::<5>),
    ..oracle::SLURRK_ALL_INGESTING
};
