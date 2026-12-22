use cantrip_api::*;
use cantrip_mechanics::{effects, time_travel::time_travel};
use cantrip_oracle as oracle;

/// "Time travel. Draw a card." (CR 701.56a, 121.1).
fn time_travel_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    time_travel(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], time_travel_and_draw), ..oracle::WIBBLY_WOBBLY_TIMEY_WIMEY };
