use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Put a bounty counter on target creature an opponent controls. For as long as that creature has a bounty counter on it, it has [the
/// ability]." (CR 122.1, 611.2b, 613.1f): one instance for each time this resolves, whatever becomes of Mathas (the rulings).
fn put_a_bounty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Bounty, 1);
    g.end_sentence();
    let ability = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
    g.add_effect(item.object, creature, ability, Duration::WhileCounter(CounterKind::Bounty));
    Ok(())
}

/// "Each opponent draws a card and gains 2 life." (CR 101.4, 113.7a): the opponents of the player who controlled the creature as it died,
/// in turn order.
fn each_opponent_draws_and_gains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    for &player in &opponents {
        g.draw(player, 1);
    }
    for &player in &opponents {
        g.gain_life(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        put_a_bounty,
        "At the beginning of your end step, put a bounty counter on target creature an opponent controls. For as long as that creature has a bounty counter on it, it has \"When this creature dies, each opponent draws a card and gains 2 life.\"",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    delayed: &[triggered(triggers::THIS_DIES, each_opponent_draws_and_gains, "When this creature dies, each opponent draws a card and gains 2 life.")],
    ..oracle::MATHAS_FIEND_SEEKER
};
