use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature blocks two or more creatures" (CR 509.3e): when a block, declared or made by an effect, brings the creatures it
/// is blocking to two or more, and not when they were already (the ruling of 2007-10-01). Asked on the first creature it newly blocks.
fn this_blocks_two_or_more(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Blocks { blocker, attacker, blocker_was, .. } = *event else { return None };
    if blocker != me.source {
        return None;
    }
    let (before, now) = (blocker_was.blocking_before(q), q.creatures_blocked_by(blocker));
    let first = now.iter().find(|id| !before.contains(id));
    if before.len() < 2 && now.len() >= 2 && first == Some(&attacker) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        block_allowance(1, "This creature can block an additional creature each combat."),
        triggered(
            when_asked(EventMask::BLOCKS, this_blocks_two_or_more),
            effects::this_gains_first_strike,
            "Whenever this creature blocks two or more creatures, it gains first strike until end of turn.",
        ),
    ],
    ..oracle::LAIRWATCH_GIANT
};
