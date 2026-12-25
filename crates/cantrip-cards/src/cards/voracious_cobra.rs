use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a creature, destroy that creature" (CR 603.2, 701.8): the shared
/// `effects::destroy_subject`, which Stinkweed Imp prints too. First strike comes from the Oracle data.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_A_CREATURE, effects::destroy_subject, "Whenever this creature deals combat damage to a creature, destroy that creature.")],
    ..oracle::VORACIOUS_COBRA
};
