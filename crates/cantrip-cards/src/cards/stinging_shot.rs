use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put three -1/-1 counters on target creature with flying." (CR 122.1, 115.1): the counters are put on as the spell resolves,
/// and a creature that has lost flying by then is not a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::minus_one_counters_on_target::<3>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::STINGING_SHOT
};
