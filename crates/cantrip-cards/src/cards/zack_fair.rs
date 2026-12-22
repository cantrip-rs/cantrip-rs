use cantrip_api::*;
use cantrip_mechanics::{attach, choose, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains indestructible until end of turn. Put Zack Fair's counters on that creature and attach an
/// Equipment that was attached to Zack Fair to that creature." The target is chosen as the ability is put on the stack, so Zack
/// himself may be chosen; sacrificed as the cost he is gone as it resolves and the ability does nothing (CR 608.2b). All his
/// counters, of every kind, as he last had them (CR 608.2h, the rulings). One Equipment is attached; with more than one that
/// was attached to him, its controller chooses (CR 701.3a), and one that cannot be attached to that creature stays where it is
/// (CR 701.3b).
fn sacrifice_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_indestructible_until_end_of_turn(g, item.object, creature);
    // Every kind together, one event (CR 608.2, 122.6).
    let puts: Vec<(ObjectId, CounterKind, i32)> = CounterKind::ALL.into_iter().map(|kind| (creature, kind, g.obj(item.object).counters(kind))).collect();
    g.add_counters_together(&puts);
    // Those attached to him as he was sacrificed that are still on the battlefield (CR 400.7) and still Equipment.
    let mut equipment = attach::equipment_last_attached_to(g, item.object);
    equipment.retain(|&id| targets::permanent(g, id) && g.chars(id).has_subtype(Subtype::Equipment));
    let chosen = match equipment.as_slice() {
        [] => None,
        [only] => Some(*only),
        _ => choose::card(g, item.controller, item.object, Purpose::Attach, equipment)?,
    };
    if let Some(equipment) = chosen {
        g.attach(equipment, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(cantrip_mechanics::effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        sacrifice_effect,
        "{1}, Sacrifice Zack Fair: Target creature you control gains indestructible until end of turn. Put Zack Fair's counters on that creature and attach an Equipment that was attached to Zack Fair to that creature.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::ZACK_FAIR
};
