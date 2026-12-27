use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::untap_targets, "{T}: Untap target land.").targets(&[targets::LAND]),
        ability(
            TAP,
            effects::untap_targets,
            "Threshold \u{2014} {T}: Untap up to three target lands. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[up_to(3, targets::land_filter)])
        .condition(you_have_threshold),
    ],
    ..oracle::KROSAN_RESTORER
};
