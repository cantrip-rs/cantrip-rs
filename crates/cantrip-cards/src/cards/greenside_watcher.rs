use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Untap target Gate." (CR 602.2, 701.26): a Gate under any player's control, a Gate that is no creature included
/// (CR 109.2), the subtype read through the card's own text (CR 612.2). The untap is `effects::untap_targets`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap target Gate.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Gate) }>)])],
    ..oracle::GREENSIDE_WATCHER
};
