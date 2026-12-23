use cantrip_api::*;
use cantrip_mechanics::{effects, fight, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice an artifact. When you do, ..." (CR 701.21a, 603.12): the artifact is chosen as the ability resolves. The
/// reflexive ability is about Ace, the attacking creature whose defending player its target follows (CR 508.5).
fn nitro_9(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::artifact_cards(select::up_to(1)))?.is_empty() {
        let card = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(card, 0), Target::Object(item.object));
    }
    Ok(())
}

/// "Put a +1/+1 counter on Ace, then it fights up to one target creature defending player controls" (CR 608.2c, 701.14a): the
/// counter comes first and counts in the fight, and is put on with no target chosen.
fn counter_then_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    fight::this_fights_first_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        nitro_9,
        "Nitro-9 \u{2014} Whenever Ace attacks, you may sacrifice an artifact. When you do, put a +1/+1 counter on Ace, then it fights up to one target creature defending player controls.",
    )],
    delayed: &[delayed_trigger(counter_then_fight, "When you do, put a +1/+1 counter on Ace, then it fights up to one target creature defending player controls.")
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS.between(0, 1)])],
    ..oracle::ACE_FEARLESS_REBEL
};
