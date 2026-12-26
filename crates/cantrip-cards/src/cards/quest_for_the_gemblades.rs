use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a creature" (CR 510.2, 603.2): each creature dealt damage is its own
/// trigger (CR 603.2c). Damage to a player or a permanent that is no creature does not count.
fn creature_you_control_deals_combat_damage_to_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Object(hurt), .. } if q.chars(*hurt).is(CardType::Creature) => {
            triggers::creature_you_control_deals_combat_damage(q, me, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_a_creature),
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever a creature you control deals combat damage to a creature, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 1).and(SACRIFICE_THIS),
            effects::plus_one_counters_on_target::<4>,
            "Remove a quest counter from this enchantment and sacrifice it: Put four +1/+1 counters on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::QUEST_FOR_THE_GEMBLADES
};
