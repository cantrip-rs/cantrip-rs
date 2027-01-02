use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature card in your graveyard." (CR 601.2f, 118.7a) and "Exile target creature or
/// planeswalker." (CR 701.13a). The reduction takes only generic mana.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_card_in_your_graveyard],
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::exile_first_target),
    ..oracle::OVERWHELMING_REMORSE
};
