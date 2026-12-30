use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield with a lifelink counter on it." The target is a creature
/// card in your graveyard; it comes back with one lifelink counter (CR 122.1b) and nothing else.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::Lifelink as usize }, 1>),
    ..oracle::UNBREAKABLE_BOND
};
