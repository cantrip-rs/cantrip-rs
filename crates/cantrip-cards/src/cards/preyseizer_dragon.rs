use cantrip_api::*;
use cantrip_mechanics::{damage_target, devour, targets, triggers};
use cantrip_oracle as oracle;

/// "Devour 2" (CR 702.82a) and "Whenever this creature attacks, it deals damage to any target equal to the number of +1/+1 counters on
/// this creature." Flying comes from the Oracle build. The counters are read where the trigger resolves, so the damage is the
/// number it has then (CR 608.2h).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        damage_equal_to_its_counters,
        "Whenever this creature attacks, it deals damage to any target equal to the number of +1/+1 counters on this creature.",
    )
    .targets(&[targets::ANY])],
    ..oracle::PREYSEIZER_DRAGON
};

fn damage_equal_to_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.state().obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    damage_target(g, item, 0, counters);
    Ok(())
}
