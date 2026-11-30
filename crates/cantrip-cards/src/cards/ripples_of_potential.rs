use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Proliferate, then choose any number of permanents you control that had a counter put on them this way. Those permanents
/// phase out." (CR 701.34a, 608.2c, 608.2d, 702.26b): the spell's controller proliferates, choosing any permanents and players
/// with a counter, theirs or an opponent's. The permanents that had a counter put on them this way are the ones the
/// proliferate's own counter events name - read from the history the moment it ends, so a permanent left out of the
/// proliferate (whatever counters it already had), a player, and a counter a replacement effect kept off are not among them.
/// Of those, only the ones the controller controls as the choice is made may be chosen, any number, none included; the chosen
/// ones phase out together (CR 702.26b), with what is attached to them, and phase in during their controller's next untap
/// step before that player untaps (CR 502.1). Phasing is no zone change, so no leaves-the-battlefield ability triggers
/// (CR 702.26d).
fn proliferate_then_phase_out_any_number_that_got_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let before = g.history().head() as usize;
    g.proliferate(you, item.object)?;
    let got_a_counter: Vec<ObjectId> = g.history().all()[before..]
        .iter()
        .filter_map(|r| if let Event::CountersPut { object, .. } = r.event { Some(object) } else { None })
        .collect();
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|id| got_a_counter.contains(id)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, eligible, select::cards(select::ANY_NUMBER).called("permanent"))?;
    g.phase_out(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], proliferate_then_phase_out_any_number_that_got_a_counter), ..oracle::RIPPLES_OF_POTENTIAL };
