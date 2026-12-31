use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each instant and sorcery card in your graveyard." (CR 601.2f, 118.7a): generic
/// mana only, so it never goes below {U}{U}.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_instant_and_sorcery_in_your_graveyard],
    ..oracle::CRYPTIC_SERPENT
};
