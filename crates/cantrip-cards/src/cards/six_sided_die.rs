use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose target creature. Roll a six-sided die." (CR 706.2, 706.3): the die is rolled as the spell resolves, and a result a
/// modifier puts outside the table does nothing. "1 — base toughness 1" is layer 7b (CR 613.4b); "-4/-4" is 7c.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    match g.roll_die(item.controller, 6).result {
        1 => g.add_effect(item.object, creature, EffectKind::SetToughness(1), Duration::EndOfTurn),
        2 => {
            g.add_counters(creature, CounterKind::MinusOne, 2);
        }
        3 => {
            g.damage(item.object, Target::Object(creature), 3);
            g.gain_life(item.controller, 3);
        }
        4 => cantrip_mechanics::pump(g, item.object, creature, -4, -4),
        5 => g.destroy(creature),
        6 => {
            g.exile(creature);
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::SIX_SIDED_DIE };
