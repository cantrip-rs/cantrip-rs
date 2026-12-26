use cantrip_api::*;
use cantrip_mechanics::{devour, select};
use cantrip_oracle as oracle;

/// "Devour X, where X is the number of creatures devoured this way" (CR 702.82a): X +1/+1 counters for each of the X creatures
/// sacrificed, so X times X.
fn devour_x(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let x = devour::sacrifice_as_it_enters(g, entering, select::creature_cards(select::ANY_NUMBER))?;
    entering.counters[CounterKind::PlusOne as usize] += x * x;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(devour_x),
    ..oracle::THROMOK_THE_INSATIABLE
};
