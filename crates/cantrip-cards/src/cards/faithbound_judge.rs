use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, targets, triggers};
use cantrip_oracle as oracle;

/// The judgment counters on `id` (CR 122.1), as it last existed on the battlefield if it has left (CR 608.2h).
fn judgment_counters(q: &dyn Query, id: ObjectId) -> i32 {
    q.obj(id).counters(CounterKind::Judgment)
}

/// "If this creature has two or fewer judgment counters on it": the intervening "if", read as the upkeep begins and again as the
/// ability resolves (CR 603.4).
fn two_or_fewer_judgment_counters(q: &dyn Query, asker: &Asker) -> bool {
    judgment_counters(q, asker.source) <= 2
}

/// "Put a judgment counter on it" (CR 122.1).
fn put_a_judgment_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Judgment, 1);
    Ok(())
}

/// "As long as this creature has three or more judgment counters on it, it can attack as though it didn't have defender" (CR
/// 702.3b, 609.4): judged as attackers are declared, so a counter it loses later takes it out of no combat. It keeps defender.
fn attacks_with_three_judgment_counters(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && judgment_counters(q, creature) >= 3
}

/// "Put a judgment counter on this Aura. Then if there are three or more judgment counters on it, enchanted player loses the
/// game." (CR 122.1, 104.3e, 608.2c): counted once the counter is there, whatever put the others, in the same resolution. Of an
/// Aura that has left, the counters it last had and the player it last enchanted (CR 608.2h).
fn judge_the_enchanted_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    put_a_judgment_counter(g, item)?;
    g.end_sentence();
    if judgment_counters(g, item.object) >= 3
        && let Some(enchanted) = g.obj(item.object).attached_player
    {
        g.lose_game(enchanted);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        judge_the_enchanted_player,
        "At the beginning of your upkeep, put a judgment counter on this Aura. Then if there are three or more judgment counters on it, enchanted player loses the game.",
    )],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::SINNERS_JUDGMENT
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        put_a_judgment_counter,
        "At the beginning of your upkeep, if this creature has two or fewer judgment counters on it, put a judgment counter on it.",
    )
    .condition(two_or_fewer_judgment_counters)],
    attacks_despite_defender: &[attacks_with_three_judgment_counters],
    ways: &[disturb::way(cost("{5}{W}{W}"), "Disturb {5}{W}{W}")],
    back: Some(&BACK),
    ..oracle::FAITHBOUND_JUDGE
};
