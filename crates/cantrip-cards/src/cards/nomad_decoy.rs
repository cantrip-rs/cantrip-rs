use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
        ability(
            cost("{W}{W}").and(TAP),
            effects::tap_targets,
            "Threshold \u{2014} {W}{W}, {T}: Tap two target creatures. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::CREATURE.between(2, 2)])
        .condition(you_have_threshold),
    ],
    ..oracle::NOMAD_DECOY
};
