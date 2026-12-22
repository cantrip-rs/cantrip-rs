use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Each opponent gains 10 life" (CR 119.3).
fn opponents_gain_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for player in opponents {
        g.gain_life(player, 10);
    }
    Ok(())
}

/// "Put a verse counter on this enchantment, then it deals damage equal to the number of verse counters on it to target player or
/// planeswalker" (CR 122.1, 120.1): gone, it gets no counter and deals as many as it had as it last existed (its ruling;
/// CR 608.2h). With an illegal target none of it happens (CR 608.2b).
fn sing(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Verse, 1);
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    damage_target(g, item, 0, verses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, opponents_gain_ten, "When this enchantment enters, each opponent gains 10 life."),
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            sing,
            "Whenever you cast an instant or sorcery spell, put a verse counter on this enchantment, then it deals damage equal to the number of verse counters on it to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::ARIA_OF_FLAME
};
