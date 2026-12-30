use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each creature you control" (CR 700.4, 603.10a,
/// 111.7): the dying creature must be one an opponent controlled and not a token; the counters go on each creature the Sentinels'
/// controller controls as the ability resolves (CR 608.2). Vraska, the Silencer prints the same nontoken death with its own effect.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_creature_an_opponent_controls_dies),
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::FIRE_NATION_SENTINELS
};
