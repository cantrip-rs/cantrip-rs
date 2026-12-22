use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// Each creature this blocks or that blocks it is checked for black as the block happens (CR 509.3b, 509.3d).
/// A black creature is not destroyed, so the trigger does nothing for it.
fn blocks_or_becomes_blocked_by_nonblack(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    let colors = q.chars(other).colors;
    if colors.has(q.words(asker.source).color(Color::Black)) {
        None
    } else {
        Fired::about(Target::Object(other))
    }
}

const TEXT: &str = "Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_nonblack),
        delayed::destroy_that_creature_at_end_of_combat,
        TEXT,
    )],
    delayed: &[delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT],
    madness: Some(mana("{B}{B}")),
    ..oracle::GORGON_RECLUSE
};
