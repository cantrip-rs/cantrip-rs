use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by a white creature" (CR 509.3b, 509.3d): once for each creature in
/// a block with this one that is white as the block happens, the color a word of the text (CR 612.2).
fn blocks_or_becomes_blocked_by_white(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    let colors = q.chars(other).colors;
    let words = q.words(asker.source);
    if colors.has(words.color(Color::White)) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_white),
        effects::this_gains_first_strike,
        "Whenever this creature blocks or becomes blocked by a white creature, this creature gains first strike until end of turn.",
    )],
    ..oracle::GHOST_HOUNDS
};
