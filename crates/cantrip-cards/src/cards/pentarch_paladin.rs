use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, targets};
use cantrip_oracle as oracle;

/// "Target permanent of the chosen color" (CR 115.1, 105.2): a permanent, any controller's, that has the color this creature chose
/// (`Query::linked_to` reads the choice this creature made); none is with no color chosen, by a permanent that became a copy of this
/// one without entering (CR 607.5a).
fn permanent_of_the_chosen_color(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let chosen = q.state().chosen_color(q.linked_to(asker));
    matches!(t, Target::Object(id) if targets::permanent(q, id) && chosen.is_some_and(|color| q.chars(id).colors.has(color)))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[
        flanking::TRIGGER,
        ability(cost("{W}{W}, {T}"), effects::destroy_first_target, "{W}{W}, {T}: Destroy target permanent of the chosen color.")
            .targets(&[target(permanent_of_the_chosen_color)]),
    ],
    ..oracle::PENTARCH_PALADIN
};
