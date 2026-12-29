use cantrip_api::*;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS;
use cantrip_mechanics::{adapt, effects};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on this creature, it gains menace until end of turn." (CR 611.2a, 702.111)
fn gains_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Menace)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}"), adapt::adapt_this::<1>, "{1}{B}: Adapt 1."),
        triggered(
            PLUS_ONE_COUNTERS_PUT_ON_THIS,
            gains_menace,
            "Whenever one or more +1/+1 counters are put on this creature, it gains menace until end of turn.",
        ),
    ],
    labels: &["Menace"],
    ..oracle::DREAMDRINKER_VAMPIRE
};
