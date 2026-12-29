use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a permanent spell with {X} in its mana cost or activate an ability with {X} in its activation cost that isn't a
/// mana ability" (CR 603.2, 110.4b), about that spell or ability; not at all once its controller has had X become 5 with it this turn
/// (CR 603.2h).
fn permanent_spell_or_ability_with_x(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    let counts = match *event {
        Event::SpellCast { spell, .. } => targets::is_permanent_card(&q.chars(spell)),
        _ => true,
    };
    triggers::you_cast_or_activate_with_x_in_the_cost(q, me, event).filter(|_| counts)
}

/// Whether the spell or ability `of` names is still on the stack.
fn on_the_stack(q: &dyn Query, of: Target) -> bool {
    q.state().stack.iter().any(|i| of == if i.kind == StackKind::Spell { Target::Object(i.object) } else { Target::Ability(i.serial) })
}

const FIVE: Question = Question::new("ChangeX", "have the value of X become 5?", "You may do this only once each turn", "X becomes 5", "Leave X");

/// "You may have the value of X become 5. Do this only once each turn." (CR 603.2h, 107.3): the choice made spends the turn, an X of
/// 5 already included, and a "no" leaves it unspent; a triggering that waited while another was done does nothing. Of a spell or ability
/// that has left the stack no X can change, so nothing is asked (CR 608.2d).
fn may_have_x_become_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) || !on_the_stack(g, item.subject) {
        return Ok(());
    }
    if ask_may(g, item.controller, item.object, Purpose::Ask(&FIVE))? {
        g.note_done(item);
        g.set_x(item.subject, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), permanent_spell_or_ability_with_x),
        may_have_x_become_five,
        "Whenever you cast a permanent spell with {X} in its mana cost or activate an ability with {X} in its activation cost that isn't a mana ability, you may have the value of X become 5. Do this only once each turn.",
    )],
    ..oracle::GLAVA_FIVE_ADVENTS_MAGE
};
