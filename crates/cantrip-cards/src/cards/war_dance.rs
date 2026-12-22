use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the number of verse counters on this enchantment" (CR 608.2h): the
/// counters it had as it last existed.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse);
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, verses, verses);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            SACRIFICE_THIS,
            grow,
            "Sacrifice this enchantment: Target creature gets +X/+X until end of turn, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::WAR_DANCE
};
