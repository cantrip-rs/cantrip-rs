use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Channel: "{4}{G}, Discard this card: Destroy target creature with flying." (CR 602.2, 118.3, 701.8a): activated from
/// hand, so the card is discarded as the cost and it is not on the battlefield; the target must have flying.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}").and(DISCARD_THIS),
        effects::destroy_first_target,
        "Channel \u{2014} {4}{G}, Discard this card: Destroy target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])
    .from(ZoneKind::Hand)],
    ..oracle::BAMBOO_GROVE_ARCHER
};
