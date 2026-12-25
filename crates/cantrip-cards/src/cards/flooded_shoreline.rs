use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Return two Islands you control to their owner's hand" is part of the cost (CR 118.1, 602.2b): tapped Islands can pay it, the two
/// just tapped for the {U}{U} among them. The land type is read through this card's words (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{U}").and(Cost::return_to_hand(2, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>)),
        effects::return_first_target_to_hand,
        "{U}{U}, Return two Islands you control to their owner's hand: Return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FLOODED_SHORELINE
};
