use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, targets, untapped_you_control};
use cantrip_oracle as oracle;

/// "{T}, Tap two untapped creatures you control: Return target permanent to its owner's hand." (CR 602.2b, 118.3). The source is
/// already tapped by {T} when the other two are chosen, so it is never one of them; a creature with summoning sickness may be
/// tapped for this cost, since no {T} symbol is involved in it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(Cost::tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Creature]) }>)),
        effects::return_first_target_to_hand,
        "{T}, Tap two untapped creatures you control: Return target permanent to its owner's hand.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::TRADEWIND_RIDER
};
