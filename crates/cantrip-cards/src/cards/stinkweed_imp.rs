use cantrip_api::*;
use cantrip_mechanics::dredge::dredge;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Destroy that creature" is the shared `effects::destroy_subject` (CR 701.8, 603.2). It is a triggered ability, not
    // deathtouch (its ruling): only combat damage triggers it.
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_A_CREATURE, effects::destroy_subject, "Whenever this creature deals combat damage to a creature, destroy that creature.")],
    // "Dredge 5 (If you would draw a card, you may mill five cards instead. If you do, return this card from your graveyard
    // to your hand.)"
    replacements: &[dredge::<5>()],
    ..oracle::STINKWEED_IMP
};
