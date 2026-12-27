use cantrip_api::*;
use cantrip_mechanics::devoid;
use cantrip_oracle as oracle;

const PAY_TO_COPY: Question = Question::new(
    "Pay",
    "pay {cost}?",
    "If you do, copy all spells you control, then copy all other activated and triggered abilities you control",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever you cast an Eldrazi spell" (CR 603.2): of any card type (a kindred one too), read as a spell.
fn you_cast_an_eldrazi_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Eldrazi)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You may pay {C}{C}. If you do, copy all spells you control, then copy all other activated and triggered abilities you control. You
/// may choose new targets for the copies." (CR 118.12, 707.10, 707.10c): the spells you control as it resolves, then the abilities you
/// control on the stack but this one. A mana ability is never there (CR 605.3b).
fn may_pay_to_copy_everything(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{C}{C}"), &PAY_TO_COPY)? {
        return Ok(());
    }
    let mine: Vec<StackItem> = g.state().stack.iter().filter(|i| i.controller == you && i.serial != item.serial).copied().collect();
    for spell in mine.iter().filter(|i| i.kind == StackKind::Spell) {
        g.copy_spell(spell.object, you, true)?;
    }
    g.end_sentence();
    for ability in mine.iter().filter(|i| i.kind != StackKind::Spell) {
        g.copy_ability(Target::Ability(ability.serial), you, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_eldrazi_spell),
        may_pay_to_copy_everything,
        "Whenever you cast an Eldrazi spell, you may pay {C}{C}. If you do, copy all spells you control, then copy all other activated and triggered abilities you control. You may choose new targets for the copies. (Mana abilities can't be copied.)",
    )],
    ..oracle::ULALEK_FUSED_ATROCITY
};
