use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

const MAY_PUT_A_CHARGE_COUNTER: Question = Question::new("Counter", "put a charge counter on this artifact?", "Chosen as Sphinx-Bone Wand's ability resolves", "Put a counter", "Don't");

/// "Whenever you cast an instant or sorcery spell, you may put a charge counter on this artifact. If you do, this artifact deals
/// damage equal to the number of charge counters on it to any target." (CR 603.2, 608.2b, 608.2d, 120.3): nothing happens if this
/// artifact has left the battlefield as the ability resolves (the rulings; an illegal target stops the ability altogether, CR 608.2b),
/// or can't have a charge counter put on it (Solemnity): that choice is impossible and isn't offered (CR 608.2d), whatever counters are
/// on it already. The counter is put only if the controller says yes as it resolves; the damage is the counters on it then.
fn put_a_charge_counter_then_damage_any_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) || g.counters_banned(item.object, g.controller(item.object), CounterKind::Charge) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_PUT_A_CHARGE_COUNTER))? {
        g.add_counters(item.object, CounterKind::Charge, 1);
        let amount = g.obj(item.object).counters(CounterKind::Charge).max(0) as u32;
        damage_target(g, item, 0, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        put_a_charge_counter_then_damage_any_target,
        "Whenever you cast an instant or sorcery spell, you may put a charge counter on this artifact. If you do, this artifact deals damage equal to the number of charge counters on it to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SPHINX_BONE_WAND
};
