use cantrip_api::*;
use cantrip_mechanics::{goad, partner_with, targets};
use cantrip_oracle as oracle;

/// "Sacrifice an artifact or creature" is a cost, and Laurine itself can pay it (CR 602.2b, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Kamber, the Plunderer",
            "Partner with Kamber, the Plunderer (When this creature enters, target player may put Kamber into their hand from their library, then shuffle.)"
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::filters::artifact_or_creature)),
            goad::goad_first_target,
            "{2}, Sacrifice an artifact or creature: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::LAURINE_THE_DIVERSION
};
