use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{R}{R}{R}: Return this card from your graveyard to your hand." An activated ability that functions only in its
/// owner's graveyard (CR 113.6m), which `from` says.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}{R}{R}"), effects::return_this_to_hand, "{1}{R}{R}{R}: Return this card from your graveyard to your hand.")
        .from(ZoneKind::Graveyard)],
    ..oracle::FIREWING_PHOENIX
};
