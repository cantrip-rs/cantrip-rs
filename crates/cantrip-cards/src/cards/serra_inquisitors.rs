use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by one or more black creatures" (CR 509.3b, 603.2c): asked of each block, and the
/// ability is `once_per_batch`, so blocks declared together trigger it once.
fn blocks_or_becomes_blocked_by_black(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    let colors = q.chars(other).colors;
    if colors.has(q.words(asker.source).color(Color::Black)) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_black),
        effects::pump_self::<2, 0>,
        "Whenever this creature blocks or becomes blocked by one or more black creatures, this creature gets +2/+0 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::SERRA_INQUISITORS
};
