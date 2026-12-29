use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard X land cards. Destroy X target lands." (CR 601.2b, 601.2h, 701.9a, 701.8,
/// 107.3i): X is announced, up to the land cards in the hand (`measured`), and is the same for the discard and the targets; the cards
/// discarded are chosen as the cost is paid. The target lands still legal as the spell resolves are destroyed.
pub static CARD: CardDef = CardDef {
    additional_cost: Some(measured(&pay::chosen::DISCARD, targets::filters::land)),
    spell: spell(&[targets::LAND.counted()], effects::destroy_each_target),
    ..oracle::SCORCHED_EARTH
};
