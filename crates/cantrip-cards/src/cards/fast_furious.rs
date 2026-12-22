use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Fast: "Discard a card, then draw two cards." (CR 701.9, 121.1): an instant. The controller discards a card of their choice
/// if they have one, then draws two whether or not they discarded.
pub static FAST: CardDef = CardDef { spell: spell(&[], |g, item| effects::discard_then_draw(g, item, 2)), ..oracle::FAST };

/// Furious: "Furious deals 3 damage to each creature without flying." (CR 120.3, 702.9): one damage event, a creature without flying.
pub static FURIOUS: CardDef = CardDef { spell: spell(&[], effects::damage_each_creature_without_flying::<3>), ..oracle::FURIOUS };

pub static CARD: CardDef = CardDef { split: Some((&FAST, &FURIOUS)), ..oracle::FAST_FURIOUS };

pub static EXTRA: &[&CardDef] = &[&FAST, &FURIOUS];
