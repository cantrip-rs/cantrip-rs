use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

/// "This creature can block Dragons as though it had reach." (CR 609.4, 702.9b): this creature alone, the creature type read from
/// its own text (CR 612.2).
fn this_creature_blocks_dragons(q: &dyn Query, asker: &Asker, blocker: ObjectId, attacker: ObjectId) -> bool {
    blocker == asker.source && q.chars(attacker).has_subtype(q.words(asker.source).subtype(Subtype::Dragon))
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from_subtype::<{ Subtype::Dragon as u16 }>("Protection from Dragons")],
    blocks_as_though_reach: &[this_creature_blocks_dragons],
    ..oracle::DRAGON_HUNTER
};
