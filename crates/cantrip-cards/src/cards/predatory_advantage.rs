use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 green Lizard creature token (CR 111.4). Predatory Advantage makes it.
pub static LIZARD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Lizard)
};

/// "That player didn't cast a creature spell this turn" (CR 601.2i): no spell this turn cast by `player` was a creature as it was
/// cast, a countered one included (the history holds every cast). Asked at the trigger and again on resolution (2009-05-01 ruling).
fn did_not_cast_a_creature_spell_this_turn(q: &dyn Query, player: PlayerId) -> bool {
    !q.history().casts_by(player).any(|cast| cast.is(CardType::Creature))
}

/// "At the beginning of each opponent's end step, if that player didn't cast a creature spell this turn" (CR 603.4): the "if" is about
/// the player the trigger is about, so it is asked with the event.
fn opponents_end_step_without_a_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::each_opponents_end_step(q, me, event).filter(|_| did_not_cast_a_creature_spell_this_turn(q, q.state().turn.active))
}

/// "If that player didn't cast a creature spell this turn, create a 2/2 green Lizard creature token." The condition is asked
/// again on resolution (CR 603.4), and the token is this ability's controller's.
fn controller_creates_a_lizard_if_none_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if did_not_cast_a_creature_spell_this_turn(g, player) {
        tokens::create(g, item.controller, &LIZARD, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, opponents_end_step_without_a_creature_spell),
        controller_creates_a_lizard_if_none_cast,
        "At the beginning of each opponent's end step, if that player didn't cast a creature spell this turn, create a 2/2 green Lizard creature token.",
    )],
    ..oracle::PREDATORY_ADVANTAGE
};
pub static EXTRA: &[&CardDef] = &[&LIZARD];
