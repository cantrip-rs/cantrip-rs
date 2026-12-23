use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "This creature enters tapped." (CR 614.1d via `mana::enters_tapped`, which sets the entering object tapped) and
/// "{2}{B}: Return this card from your graveyard to your hand." An activated ability that functions only in its owner's
/// graveyard (CR 113.6m), which `from` says; nothing if the card has left it by the time the ability resolves (CR 400.7).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(cost("{2}{B}"), effects::return_this_to_hand, "{2}{B}: Return this card from your graveyard to your hand.")
        .from(ZoneKind::Graveyard)],
    ..oracle::CLAY_REVENANT
};
