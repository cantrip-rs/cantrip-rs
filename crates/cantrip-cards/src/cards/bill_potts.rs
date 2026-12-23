use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "You cast an instant or sorcery spell that targets only Bill Potts or activate an ability that targets only Bill Potts" (CR
/// 115.1, 601.2c, 602.2b): every target it was announced with is Bill, however many times chosen, and there is one. A mana
/// ability has no target (CR 605.1a), so none is meant. About the spell or the ability on the stack.
fn aimed_at_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Event::SpellCast { spell, player, .. } = *event {
        let chars = q.chars(spell);
        let yours = player == me.controller && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery));
        return (yours && targets::spell_targeting_only_one_object(q, spell)?.1 == me.source).then_some(Target::Object(spell)).and_then(Fired::about);
    }
    let (_, player, _) = triggers::activation(q, event)?;
    let Target::Ability(serial) = triggers::activated_ability_on_stack(q, event)? else { return None };
    let state = q.state();
    let ability = state.stack.iter().find(|i| i.serial == serial)?;
    let mut chosen = state.targets(ability).iter().filter(|&&t| t != Target::None).peekable();
    let only_this = chosen.peek().is_some() && chosen.all(|&t| t == Target::Object(me.source));
    (player == me.controller && only_this).then_some(Target::Ability(serial)).and_then(Fired::about)
}

/// "Copy that spell or ability. You may choose new targets for the copy" (CR 707.10, 707.10c).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match item.subject {
        Target::Object(spell) => drop(g.copy_spell(spell, item.controller, true)?),
        ability => drop(g.copy_ability(ability, item.controller, true)?),
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), aimed_at_only_this),
        copy_it,
        "Whenever you cast an instant or sorcery spell that targets only Bill Potts or activate an ability that targets only Bill Potts, copy that spell or ability. You may choose new targets for the copy. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::BILL_POTTS
};
