use cantrip_api::*;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS;
use cantrip_mechanics::{adapt, effects};
use cantrip_oracle as oracle;

/// "It gains double strike until end of turn." (CR 702.4, 611.2a.)
fn gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{W}"), adapt::adapt_this::<1>, "{2}{W}: Adapt 1."),
        triggered(PLUS_ONE_COUNTERS_PUT_ON_THIS, gain_double_strike, "Whenever one or more +1/+1 counters are put on this creature, it gains double strike until end of turn."),
    ],
    ..oracle::KNIGHTED_MYR
};
