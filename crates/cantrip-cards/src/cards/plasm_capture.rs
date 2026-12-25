use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. At the beginning of your next first main phase, add X mana in any combination of colors, where X is that
/// spell's mana value." The mana is owed whether or not the spell could be countered. A first main phase is a turn's precombat one
/// (CR 505.1a), so cast during your own first main phase or later this waits for your next turn, unlike Mana Drain's "next main
/// phase".
fn counter_then_owe_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = cantrip_mechanics::counter_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::PrecombatMain, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Object(spell),
    );
    Ok(())
}

/// "Add X mana in any combination of colors, where X is that spell's mana value" (CR 106.4): the value the spell had on the stack,
/// its announced X included (CR 202.3e, 608.2h), and each mana's color chosen on its own.
fn add_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let (asker, value) = (g.item_asker(item, item.controller), g.mana_value(spell));
    mana::add_in_any_combination(g, &asker, ColorSet(0b11111), value)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_owe_mana),
    delayed: &[delayed_trigger(
        add_that_spells_mana_value,
        "At the beginning of your next first main phase, add X mana in any combination of colors, where X is that spell's mana value.",
    )
    .produces_mana()],
    ..oracle::PLASM_CAPTURE
};
