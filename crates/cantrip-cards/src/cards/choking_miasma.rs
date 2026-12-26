use cantrip_api::*;
use cantrip_mechanics::{counters, effects};
use cantrip_oracle as oracle;

/// "If this spell was kicked, put a +1/+1 counter on a creature you control. All creatures get -2/-2 until end of turn." The
/// counter is put first, only if the spell was kicked (CR 702.33d), on a creature the caster chooses as it resolves rather than
/// targets (CR 608.2d); then every creature gets -2/-2 until end of turn (CR 611.2a), the counter included. Nothing is targeted.
fn counter_if_kicked_then_all_creatures_get_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        counters::put_on_creature_you_control(g, item, CounterKind::PlusOne, 1)?;
    }
    effects::all_creatures_get::<-2, -2>(g, item)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    spell: spell(&[], counter_if_kicked_then_all_creatures_get_minus_two),
    ..oracle::CHOKING_MIASMA
};
