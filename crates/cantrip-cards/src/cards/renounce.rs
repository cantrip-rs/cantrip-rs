use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Sacrifice any number of permanents. You gain 2 life for each permanent sacrificed this way." (CR 701.21a, 608.2d, 119.3): the
/// controller chooses, as the spell resolves and not as a cost, any number of the permanents they control, none included, and they
/// are sacrificed together. They gain 2 life for each one really sacrificed, nothing when none is.
fn sacrifice_any_number_of_permanents_gain_two_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let permanents = g.permanents_of(you);
    let chosen = choose::select(g, you, item.object, Purpose::Sacrifice, permanents, select::Selection::new(select::ANY_NUMBER))?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    g.gain_life(you, 2 * sacrificed as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], sacrifice_any_number_of_permanents_gain_two_each),
    ..oracle::RENOUNCE
};
