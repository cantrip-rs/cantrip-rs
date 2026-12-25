use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains
/// tapped" (CR 701.26a, 611.2b). Islandwalk comes from the oracle JSON; the card sets `may_not_untap` for "You may choose not to
/// untap this creature during your untap step" (CR 502.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
        "{T}: Tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.",
    )
    .targets(&[targets::CREATURE])],
    may_not_untap: true,
    ..oracle::SAND_SQUID
};
