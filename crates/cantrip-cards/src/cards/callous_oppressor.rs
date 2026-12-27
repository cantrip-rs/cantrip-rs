use cantrip_api::*;
use cantrip_mechanics::{choose, chosen_type, effects, targets};
use cantrip_oracle as oracle;

/// "As this creature enters, an opponent chooses a creature type." (CR 614.12a, 608.2d): the opponent is one of its controller's
/// choice; the type is kept on this creature (CR 607.2d). With no opponent left nothing is chosen.
fn an_opponent_chooses_a_type(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let verb = "chooses a creature type; this creature can't take creatures of that type";
    if let Some(opponent) = choose::an_opponent(g, entering.controller, entering.object, verb, 0)? {
        entering.chosen_subtype = Some(chosen_type::creature_type_now(g, opponent, entering.object)?);
    }
    Ok(())
}

/// "Target creature that isn't of the chosen type" (CR 115.1, 607.2d): every creature while no type was chosen.
fn creature_not_of_the_chosen_type(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let chosen = q.state().chosen_subtype(q.linked_to(asker));
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && !chosen.is_some_and(|chosen| q.chars(id).has_subtype(chosen)))
}

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap this creature during your untap step." (CR 502.3)
    may_not_untap: true,
    enters: Some(an_opponent_chooses_a_type),
    abilities: &[ability(
        TAP,
        effects::gain_control_of_target_while_source_tapped,
        "{T}: Gain control of target creature that isn't of the chosen type for as long as this creature remains tapped.",
    )
    .targets(&[target(creature_not_of_the_chosen_type)])],
    ..oracle::CALLOUS_OPPRESSOR
};
