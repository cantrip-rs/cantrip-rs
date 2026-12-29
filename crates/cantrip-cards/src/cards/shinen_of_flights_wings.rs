use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Channel: "{U}, Discard this card: Target creature gains flying until end of turn." (CR 602.2, 118.3, 611.2a): activated from
/// hand, so the card is discarded as the cost; flying lasts until the end of the turn.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(DISCARD_THIS),
        effects::first_target_gains_flying,
        "Channel \u{2014} {U}, Discard this card: Target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])
    .from(ZoneKind::Hand)],
    ..oracle::SHINEN_OF_FLIGHTS_WINGS
};
