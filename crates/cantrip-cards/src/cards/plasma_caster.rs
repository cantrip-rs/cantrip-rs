use cantrip_api::*;
use cantrip_mechanics::{attach, damage_target, effects, exile_target, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The equipped creature the ability means: the one this Equipment is on as the ability is activated, and still that one once it is on the
/// stack, wherever the Equipment has gone since (the ruling) - the last one it had been attached to by then (`Query::event_data`).
fn equipped_creature_as_activated(q: &dyn Query, equipment: ObjectId) -> Option<ObjectId> {
    let [activated, _] = q.event_data();
    if activated == u32::MAX {
        return q.obj(equipment).attached_to;
    }
    q.events().get(..activated as usize).unwrap_or(&[]).iter().rev().find_map(|r| match r.event {
        Event::Attached { attachment, to: Target::Object(host), .. } if attachment == equipment => Some(host),
        _ => None,
    })
}

/// "Target creature that's blocking equipped creature" (CR 509.1g, 301.5): with this Equipment on nothing, or on a creature nothing blocks,
/// there is no such creature. One whose attacker has left combat blocks it no longer (CR 506.4), and is no legal target (CR 608.2b).
fn creature_blocking_equipped_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && equipped_creature_as_activated(q, asker.source)
            .is_some_and(|host| q.is_attacking(host) && t.object().is_some_and(|id| q.creatures_blocking(host).contains(&id)))
}

/// "Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it." (CR 705.1, 705.2)
fn exile_or_burn_the_chosen_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        exile_target(g, item, 0);
    } else {
        damage_target(g, item, 0, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS,
            effects::you_get_energy::<2>,
            "Whenever equipped creature attacks, you get {E}{E} (two energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            exile_or_burn_the_chosen_creature,
            "Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it.",
        )
        .targets(&[target(creature_blocking_equipped_creature)]),
        attach::equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::PLASMA_CASTER
};
