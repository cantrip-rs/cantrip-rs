use cantrip_api::*;
use cantrip_mechanics::{copy, devoid};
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
/// control on the stack but this one, the copies of each put onto the stack in the order you say (CR 405.3, 608.2f). A mana ability is
/// never there (CR 605.3b).
fn may_pay_to_copy_everything(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{C}{C}"), &PAY_TO_COPY)? {
        return Ok(());
    }
    let mine: Vec<StackItem> = g.state().stack.iter().filter(|i| i.controller == you && i.serial != item.serial).copied().collect();
    let (spells, abilities): (Vec<StackItem>, Vec<StackItem>) = mine.into_iter().partition(|i| i.kind == StackKind::Spell);
    let spells = spells.iter().map(|i| Target::Object(i.object)).collect();
    for spell in copy::in_the_order_copied(g, item, spells, "next spell to copy, the last copy resolving first")? {
        if let Target::Object(spell) = spell {
            g.copy_spell(spell, you, true)?;
        }
    }
    g.end_sentence();
    let abilities = abilities.iter().map(|i| Target::Ability(i.serial)).collect();
    for ability in copy::in_the_order_copied(g, item, abilities, "next ability to copy, the last copy resolving first")? {
        g.copy_ability(ability, you, true)?;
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
