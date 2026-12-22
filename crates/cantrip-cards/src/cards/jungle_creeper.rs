use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}{B}{G}: Return this card from your graveyard to your hand." An activated ability that functions only in its
/// owner's graveyard (CR 113.6m), which `from` says.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{B}{G}"), effects::return_this_to_hand, "{3}{B}{G}: Return this card from your graveyard to your hand.")
        .from(ZoneKind::Graveyard)],
    ..oracle::JUNGLE_CREEPER
};
