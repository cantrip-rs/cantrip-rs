use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, history, pump};
use cantrip_oracle as oracle;

/// "Whenever this creature's cumulative upkeep is paid" (CR 702.24a, 603.2), about the {B} and {R} spent on it, counted as it was paid.
fn its_cumulative_upkeep_is_paid(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CumulativeUpkeep { permanent, paid: true, .. } if *permanent == me.source => {
            let spent = history::mana_spent_on_cumulative_upkeep(q, *permanent);
            Some(Fired { subject: Target::None, data: [spent.get(Mana::B) + spent.get(Mana::R), 0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            when_asked(EventMask::CUMULATIVE_UPKEEP, its_cumulative_upkeep_is_paid),
            |g, item| {
                pump(g, item.object, item.object, item.data[0] as i32, 0);
                Ok(())
            },
            "Whenever this creature's cumulative upkeep is paid, it gets +1/+0 until end of turn for each {B} or {R} spent this way.",
        ),
    ],
    ..oracle::BALDUVIAN_FALLEN
};
