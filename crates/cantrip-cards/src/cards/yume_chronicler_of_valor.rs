use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

/// "The first spell you cast during each of your turns has assist" (CR 702.132a, 601.2f): on its controller's own turn, with no
/// other spell cast by them this turn, one cast before Yume came to the battlefield included.
fn first_spell_of_your_turn_has_assist(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    let assist = caster == q.controller(source)
        && q.state().turn.active == caster
        && cost_reduction::first_spell_you_cast_this_turn(q, spell, caster, |_| true);
    PayWith { assist, ..PayWith::NONE }
}

/// "When you cast that spell, if another player spent mana to cast it" (CR 603.2, 603.4, 601.2h): that player is what the trigger is
/// about. The "if" is asked as the spell is cast and not again: what was spent on it can't change before the ability resolves.
fn that_spell_was_paid_for_by_another(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, nth: 1, .. } = *event else { return None };
    if player != me.controller || q.state().turn.active != player {
        return None;
    }
    q.history().this_turn().iter().find_map(|r| match r.event {
        Event::ManaSpent { player: helper, on, cast: true, .. } if on == spell && helper != player => Fired::about(Target::Player(helper)),
        _ => None,
    })
}

/// "You and that player each draw a card" (CR 121.2c).
fn you_and_that_player_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(helper) = item.subject {
        effects::you_and_player_each_draw(g, item.controller, helper, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    grants_pay_with: &[first_spell_of_your_turn_has_assist],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, that_spell_was_paid_for_by_another),
        you_and_that_player_draw,
        "When you cast that spell, if another player spent mana to cast it, you and that player each draw a card.",
    )],
    ..oracle::YUME_CHRONICLER_OF_VALOR
};
