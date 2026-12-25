use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question =
    Question::new("Pay", "pay {cost} to copy that spell for each creature chosen?", "Each copy targets a different one of them", "Pay {cost}", "Don't pay");

/// "Whenever you cast a noncreature spell that targets only Feather" (CR 603.2, 115.1): an Aura spell is one too.
fn noncreature_spell_aimed_at_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let fires = player == me.controller && only == me.source && !q.chars(spell).is(CardType::Creature);
    fires.then_some(Target::Object(spell)).and_then(Fired::about)
}

/// "Choose any number of other creatures that spell could target and pay {2} for each of those creatures. If you do, for each of those
/// creatures, copy that spell. The copy targets that creature." (CR 608.2d, 118.12, 707.10): other than Feather, whom the text
/// names (CR 201.5), whatever the spell targets by now; whoever controls them, in the order
/// their copies are put onto the stack, so the last chosen resolves first (the rulings). All are paid for or none is.
fn choose_pay_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut others = g.things_it_could_target(item.subject);
    others.retain(|&t| matches!(t, Target::Object(id) if id != item.object && targets::permanent(&*g, id) && g.chars(id).is(CardType::Creature)));
    let chosen = choose::any_number_of_targets(g, item.controller, item.object, others, "creatures to copy the spell for, {2} each, the last one resolving first")?;
    let mana = generic(2 * chosen.len() as u32);
    if !chosen.is_empty() && g.may_pay(g.item_asker(item, item.controller), item.object, Cost::mana(mana), &PAY)? {
        g.copy_targeting_each(item.subject, item.controller, &chosen)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, noncreature_spell_aimed_at_only_this),
        choose_pay_and_copy,
        "Whenever you cast a noncreature spell that targets only Feather, you may choose any number of other creatures that spell could target and pay {2} for each of those creatures. If you do, for each of those creatures, copy that spell. The copy targets that creature. (Copies of permanent spells become tokens.)",
    )],
    ..oracle::FEATHER_RADIANT_ARBITER
};
