use cantrip_api::*;
use cantrip_mechanics::{effects, history::done_this_turn, tokens, triggers};
use cantrip_oracle as oracle;

const PAY_LIFE: Question = Question::new("Pay", "pay {cost} for a Hero token?", "Only once each turn", "Pay {cost}", "Don't pay");

/// "Whenever you cast a noncreature spell" (CR 603.2), about the spell; not at all once this turn's payment has been made
/// (CR 603.2h).
fn noncreature_spell_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::noncreature_spell_you_cast_about_it(q, me, event)
}

/// "You may pay X life, where X is that spell's mana value. If you do, create a 1/1 colorless Hero creature token and put X
/// +1/+1 counters on it. Do this only once each turn." (CR 118.12, 119.4, 202.3e, 603.2h, 608.2h): X is the spell's mana
/// value as it is on the stack, or as it last was there. A trigger already waiting when a payment was made can't make another.
/// Every token made gets the counters.
fn throw_wide_the_gates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    if g.history().done_by(item) {
        return Ok(());
    }
    let x = g.mana_value(spell);
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, Cost::pay_life(x), &PAY_LIFE)? {
        g.note_done(item);
        let heroes = tokens::create(g, you, &tokens::HERO_1_1_COLORLESS, 1)?;
        effects::counters_on_each(g, &heroes, CounterKind::PlusOne, x as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, noncreature_spell_unless_done),
        throw_wide_the_gates,
        "Throw Wide the Gates \u{2014} Whenever you cast a noncreature spell, you may pay X life, where X is that spell's mana value. If you do, create a 1/1 colorless Hero creature token and put X +1/+1 counters on it. Do this only once each turn.",
    )],
    ..oracle::GRAHA_TIA_SCION_REBORN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HERO_1_1_COLORLESS];
