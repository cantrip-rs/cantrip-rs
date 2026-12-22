use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// Spiteful Squad: "This creature enters with two +1/+1 counters on it" (CR 614.1c), and "When this creature dies, put its counters
/// on target creature you control" (CR 122.6, 603.10a): every kind of counter it had as it last was, put together (see
/// `effects::put_its_counters_on_target`). Deathtouch is printed in its keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::put_its_counters_on_target,
        "When this creature dies, put its counters on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    ..oracle::SPITEFUL_SQUAD
};
