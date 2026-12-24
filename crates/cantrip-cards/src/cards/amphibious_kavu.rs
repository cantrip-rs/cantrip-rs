use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures" (CR 509.3b, 603.2c): asked of each
/// block, and the ability is `once_per_batch`, so blocks declared together trigger it once.
fn blocks_or_becomes_blocked_by_blue_or_black(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    let colors = q.chars(other).colors;
    let words = q.words(asker.source);
    if colors.has(words.color(Color::Blue)) || colors.has(words.color(Color::Black)) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_blue_or_black),
        effects::pump_self::<3, 3>,
        "Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures, this creature gets +3/+3 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::AMPHIBIOUS_KAVU
};
