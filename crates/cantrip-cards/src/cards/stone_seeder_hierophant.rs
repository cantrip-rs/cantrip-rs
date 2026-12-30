use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, untap this creature." (CR 603.2, 701.26b): landfall untaps this creature
/// through the shared `effects::untap_self`. "{T}: Untap target land." (CR 602.2) is the shared `effects::untap_targets`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LANDFALL,
            effects::untap_self,
            "Landfall \u{2014} Whenever a land you control enters, untap this creature.",
        ),
        ability(TAP, effects::untap_targets, "{T}: Untap target land.")
            .targets(&[targets::LAND]),
    ],
    ..oracle::STONE_SEEDER_HIEROPHANT
};
