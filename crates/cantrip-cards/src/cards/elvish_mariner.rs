use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you scry" (CR 701.22, 603.2, 601.2c): the amount of the event that triggers it is the number of cards looked at while
/// scrying (`Event::Scried`'s `looked`), not the number scried. `triggers::you_scry` puts the scry number first in `data`, so this
/// matcher puts the cards looked at there, where `counted_by_amount` reads it as "up to that many target ...".
fn you_scry_looking_at(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_scry(q, me, event)?;
    Some(Fired { subject: Target::None, data: [fired.data[1], 0] })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, |g, item| effects::scry(g, item, 1), "Whenever this creature attacks, scry 1."),
        triggered(
            when_asked(EventMask::SCRIED, you_scry_looking_at),
            effects::tap_targets,
            "Whenever you scry, tap up to X target nonland permanents, where X is the number of cards looked at while scrying this way.",
        )
        .targets(&[targets::NONLAND_PERMANENT.between(0, TargetSpec::COUNTED)])
        .counted_by_amount(),
    ],
    ..oracle::ELVISH_MARINER
};
