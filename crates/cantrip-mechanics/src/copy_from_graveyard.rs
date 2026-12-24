//! The ability eternalize (CR 702.129a), embalm (CR 702.128a) and encore (CR 702.141a) share: "[Cost], Exile this card from your
//! graveyard: Create a token that's a copy of it ... Activate only as a sorcery." They differ in how many tokens there are and in
//! what follows, which the caller's `make_token` does.

use cantrip_api::*;

/// The ability, `make_token` its effect: it makes the token from the card as it was in the graveyard, whose copiable values
/// are read from the object that was exiled to pay (CR 608.2h). `cost` is what is paid besides exiling this card.
pub(crate) const fn ability(cost: Cost, make_token: Effect, text: &'static str) -> AbilityDef {
    cantrip_api::ability(cost.and(EXILE_THIS), make_token, text).sorcery_speed().from(ZoneKind::Graveyard)
}
