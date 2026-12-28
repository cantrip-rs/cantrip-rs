use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, replacements, triggers};
use cantrip_oracle as oracle;

/// "As long as an opponent lost life this turn, each other Vampire you control enters with an additional +1/+1 counter on it"
/// (CR 614.1d, 122.6): another permanent with the Vampire subtype about to enter under this card's controller, as it would
/// exist there (CR 614.12), while an opponent has lost life this turn, asked as each enters.
fn another_vampire_enters_after_an_opponent_lost_life(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let vampire = q.words(asker.source).subtype(Subtype::Vampire);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).has_subtype(vampire))
        && history::an_opponent_lost_life(q, asker)
}

/// Menace is a core keyword. "When this creature enters, if an opponent lost life this turn, ..." is an intervening "if" (CR 603.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_other_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        "When this creature enters, if an opponent lost life this turn, put a +1/+1 counter on each other Vampire you control.",
    )
    .condition(history::an_opponent_lost_life)],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_vampire_enters_after_an_opponent_lost_life,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    ..oracle::VAMPIRE_SOCIALITE
};
