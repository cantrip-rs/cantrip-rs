use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures can't block." (CR 509.1b): no creature, whoever controls it, may block; asked of each possible block.
fn creatures_cant_block(_: &dyn Query, _: ObjectId, _: ObjectId, _: ObjectId) -> bool {
    false
}

pub static CARD: CardDef = CardDef { block_rules: &[creatures_cant_block], ..oracle::BEDLAM };
