use cantrip_api::*;
use cantrip_mechanics::{monarch, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent becomes the monarch. You can't become the monarch this turn." (CR 726.1, 101.2, 611.2a).
fn target_opponent_becomes_the_monarch_and_you_cant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    monarch::target_player_becomes_the_monarch(g, item)?;
    g.add_player_effect(item.controller, item.object, EffectKind::CantBecomeMonarch(item.controller), Duration::EndOfTurn);
    Ok(())
}

/// "If damage would be dealt to Jared Carthalion while you're the monarch" (CR 615.1).
fn dealt_to_it_while_you_are_the_monarch(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Object(asker.source) && q.state().player(asker.controller).monarch
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_opponent_becomes_the_monarch_and_you_cant,
        "When Jared Carthalion enters, target opponent becomes the monarch. You can't become the monarch this turn.",
    )
    .targets(&[targets::OPPONENT])],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts that many +1/+1 counters on it",
        applies: dealt_to_it_while_you_are_the_monarch,
        amount: PreventionAmount::All,
        then: Some(prevention::put_that_many_plus_one_counters_on_this),
    }],
    ..oracle::JARED_CARTHALION_TRUE_HEIR
};
