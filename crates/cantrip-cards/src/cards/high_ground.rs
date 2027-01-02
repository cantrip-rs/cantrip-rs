use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each creature you control can block an additional creature each combat." (CR 509.1a), a `CardDef::additional_blocks` entry:
/// the rule is the enchantment's, not an ability given to the creature (CR 113.1a), so a creature that loses its abilities still
/// blocks one more. "You" is whoever controls the enchantment now (CR 109.5); each copy adds its own one (the card's ruling).
fn your_creatures_block_one_more(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> u32 {
    u32::from(q.controller(source) == q.controller(blocker))
}

pub static CARD: CardDef = CardDef { additional_blocks: &[your_creatures_block_one_more], ..oracle::HIGH_GROUND };
