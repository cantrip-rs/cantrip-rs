use cantrip_api::*;
use cantrip_mechanics::{effects, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life, put a +1/+1 counter on target creature you control. If you have a full party, put three +1/+1 counters on
/// that creature instead" (CR 603.2, 700.8c): the party is read as the ability resolves (CR 608.2h); nothing if the target is no
/// longer a creature you control (CR 608.2b).
fn counters_on_target_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if party::full(g, item.controller) { 3 } else { 1 };
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{W}, {T}: Another target creature you control gains lifelink until end of turn" (CR 602.2, 611.2a, 702.15b).
        ability(
            cost("{W}, {T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "{W}, {T}: Another target creature you control gains lifelink until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        triggered(
            triggers::YOU_GAIN_LIFE,
            counters_on_target_by_party,
            "Whenever you gain life, put a +1/+1 counter on target creature you control. If you have a full party, put three +1/+1 counters on that creature instead.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::THE_DESTINED_WHITE_MAGE
};
