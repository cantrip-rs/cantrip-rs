use cantrip_api::*;
use cantrip_mechanics::{effects, not_your_turn};
use cantrip_oracle as oracle;

/// "{0}: Return this land to its owner's hand. Activate only if it's not your turn." (CR 602.5b): no {T}, so it may be
/// tapped; "your" is its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{0}"), effects::return_this_to_hand, "{0}: Return this land to its owner's hand. Activate only if it's not your turn.")
            .condition(not_your_turn),
    ],
    ..oracle::GHOST_TOWN
};
