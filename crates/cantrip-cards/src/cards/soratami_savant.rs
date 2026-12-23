use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}, Return a land you control to its owner's hand: Counter target spell unless its controller pays {3}." (CR 118.3, 602.2,
/// 701.6a): returning the land is part of the cost, so it is paid before the ability is put on the stack and is not undone if the
/// spell resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(return_to_hand(1, targets::filters::land)),
        effects::counter_first_target_unless_pays::<3>,
        "{3}, Return a land you control to its owner's hand: Counter target spell unless its controller pays {3}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::SORATAMI_SAVANT
};
