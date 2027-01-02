use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a bounty counter on target creature or planeswalker." (CR 122.1, 608.2b)
fn bounty_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(permanent, CounterKind::Bounty, 1);
    Ok(())
}

/// "A creature or planeswalker an opponent controls with a bounty counter on it is dealt damage" (CR 120.2, 603.2c): judged as the
/// damage is dealt, before state-based actions.
fn a_bountied_creature_or_planeswalker_of_an_opponent(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt)
        if (q.chars(hurt).is(CardType::Creature) || q.chars(hurt).is(CardType::Planeswalker))
            && q.state().opponents(me.controller).any(|p| p == q.controller(hurt))
            && q.state().obj(hurt).counters(CounterKind::Bounty) > 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, bounty_counter, "{T}: Put a bounty counter on target creature or planeswalker. Activate only as a sorcery.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER])
            .sorcery_speed(),
        triggered(
            when_dealt_damage(a_bountied_creature_or_planeswalker_of_an_opponent),
            effects::destroy_subject,
            "Whenever a creature or planeswalker an opponent controls with a bounty counter on it is dealt damage, destroy it.",
        ),
    ],
    ..oracle::TERMINATION_FACILITATOR
};
