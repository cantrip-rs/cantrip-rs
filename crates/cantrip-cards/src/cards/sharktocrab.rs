use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}{U}"), adapt::adapt_this::<1>, "{2}{G}{U}: Adapt 1."),
        triggered(
            triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
            effects::tap_and_keep_tapped,
            "Whenever one or more +1/+1 counters are put on this creature, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::SHARKTOCRAB
};
