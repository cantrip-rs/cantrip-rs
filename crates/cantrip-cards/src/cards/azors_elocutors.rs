use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a filibuster counter on this creature. Then if this creature has five or more filibuster counters on it, you win the
/// game." (CR 104.2b, 608.2h): the counters as it last existed if it has left.
fn filibuster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Filibuster, 1);
    g.end_sentence();
    if g.obj(item.object).counters(CounterKind::Filibuster) >= 5 {
        effects::you_win_the_game(g, item)?;
    }
    Ok(())
}

/// "Whenever a source deals damage to you" (CR 120.2, 603.2): one trigger for each source, whatever amount it deals at once
/// (the ruling), with the source as the subject the trigger sums by.
fn a_source_deals_damage_to_you(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), amount, .. } if *player == me.controller && *amount > 0 => Fired::about(Target::Object(*source)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            filibuster,
            "At the beginning of your upkeep, put a filibuster counter on this creature. Then if this creature has five or more filibuster counters on it, you win the game.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, a_source_deals_damage_to_you),
            effects::remove_a_counter_from_this::<{ CounterKind::Filibuster as usize }>,
            "Whenever a source deals damage to you, remove a filibuster counter from this creature.",
        )
        .sums_per_subject(),
    ],
    ..oracle::AZORS_ELOCUTORS
};
