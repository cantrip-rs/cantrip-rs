use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks two or more creatures" (CR 509.3a, 603.2): once for its declaration as a blocker, when the
/// creatures it was declared to block are two or more.
fn this_blocks_two_or_more(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::this_blocks(q, me.source, event)?;
    (q.state().blocks.iter().filter(|block| block.blocker == me.source).count() >= 2).then_some(fired)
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
