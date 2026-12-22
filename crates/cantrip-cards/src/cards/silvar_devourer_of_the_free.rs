use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "Sacrifice a Human" (CR 701.21a, CR 205.3m): a permanent with the Human creature type, read through the words of the card that
/// says it (CR 612). Silvar is a Cat Nightmare, so Silvar itself cannot be the creature sacrificed.
fn human(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Trynn, Champion of Freedom",
            "Partner with Trynn, Champion of Freedom (When this creature enters, target player may put Trynn into their hand from their library, then shuffle.)"
        ),
        // "Sacrifice a Human: Put a +1/+1 counter on Silvar. It gains indestructible until end of turn." (CR 701.21a, 122.1, 611.2a):
        // the sacrificed creature is any Human its controller controls, Silvar itself not one; the counter and the indestructibility
        // are on Silvar as it is then (CR 608.2h), for the rest of the turn.
        ability(
            sacrifice(1, human),
            effects::plus_one_counters_on_this_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Indestructible]).0 }>,
            "Sacrifice a Human: Put a +1/+1 counter on Silvar. It gains indestructible until end of turn.",
        ),
    ],
    ..oracle::SILVAR_DEVOURER_OF_THE_FREE
};
