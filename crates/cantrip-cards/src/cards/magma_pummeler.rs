use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "If damage would be dealt to this creature while it has a +1/+1 counter on it" (CR 615.1).
fn damage_to_it_while_it_has_a_counter(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    prevention::damage_to_this(q, asker, d) && q.obj(asker.source).counters(CounterKind::PlusOne) > 0
}

/// "Prevent that damage and remove that many +1/+1 counters from it. When one or more counters are removed from this creature this way,
/// it deals that much damage to any target." (CR 615.5, 603.12): there is a counter to remove whenever this applies, so the ability always
/// triggers. "That much" is the damage it would have been dealt, though it had fewer counters (the ruling).
fn remove_counters_and_deal_that_much(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let ability = AbilityRef::delayed(g.card_id(&CARD), 0);
    g.reflexive_trigger_counted(asker.source, asker.controller, ability, Target::None, prevention::that_much(damage));
    prevention::remove_that_many_plus_one_counters_from_this(g, asker, damage)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    preventions: &[PreventionDef {
        hint: "prevents the damage, removes that many +1/+1 counters, and deals that much damage to any target",
        applies: damage_to_it_while_it_has_a_counter,
        amount: PreventionAmount::All,
        then: Some(remove_counters_and_deal_that_much),
    }],
    delayed: &[delayed_trigger(
        effects::damage_first_target_x,
        "When one or more counters are removed from this creature this way, it deals that much damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MAGMA_PUMMELER
};
