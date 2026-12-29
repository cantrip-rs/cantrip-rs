use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is your devotion to black. Destroy target creature." (CR 601.2f, 118.7a): the shared
/// reduction of the generic mana, counted as the total cost is determined (the spell itself is not a permanent, so it adds nothing),
/// and the destruction of the one target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    own_cost_changes: &[devotion::less_by_devotion_to::<{ 1 << Color::Black as u8 }>],
    ..oracle::DRAG_TO_THE_UNDERWORLD
};
