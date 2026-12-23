use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

static EXILE: Question = Question::new(
    "ExileForFireflux",
    "exile the chosen attacking creature?",
    "If you do, reveal cards from the top of your library until you reveal a creature card and put it onto the battlefield tapped and attacking",
    "Exile",
    "Don't exile",
);

/// "Another target attacking creature you control" (CR 115.1, 506.4, 109.5).
fn another_attacking_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANOTHER_ATTACKING_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "You may exile another target attacking creature you control. If you do, reveal cards from the top of your library until you reveal
/// a creature card. Put that card onto the battlefield tapped and attacking ..." (CR 608.2c-d): "if you do" is the choice to exile it.
fn may_exile_then_reveal_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE))? {
        effects::exile_first_target(g, item)?;
        combat::reveal_creature_onto_battlefield_attacking(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_exile_then_reveal_a_creature,
        "Whenever this creature attacks, you may exile another target attacking creature you control. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order.",
    )
    .targets(&[target(another_attacking_creature_you_control)])],
    ..oracle::FIREFLUX_SQUAD
};
