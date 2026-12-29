use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Counter all other spells." (CR 701.6a, 608.2c): every spell on the stack but this one, its controller's own too, in one
/// instruction. Abilities aren't spells. A spell that can't be countered stays (CR 101.2).
fn counter_all_other_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<(ObjectId, usize)> = g
        .state()
        .stack
        .iter()
        .enumerate()
        .filter(|(_, on_stack)| on_stack.kind == StackKind::Spell && on_stack.object != item.object)
        .map(|(at, on_stack)| (on_stack.object, at))
        .collect();
    g.counter_items(&others);
    Ok(())
}

/// "Switch each creature's power and toughness until end of turn." (CR 613.4d, 611.2c): the creatures there as it resolves.
fn switch_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    instruction(g, |g| {
        for &creature in &creatures {
            effects::switch_power_toughness_this_turn(g, item.object, creature);
        }
    });
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(counter_all_other_spells, "Counter all other spells."),
    mode(switch_each_creature, "Switch each creature's power and toughness until end of turn."),
    // A rule of the game, not a change to the creatures there now: one that enters later can't be blocked either (CR 611.2c).
    mode(lasting_rules::lasting_rule_this_turn, "Creatures can't be blocked this turn."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    lasting_rules: &[LastingRule { text: "Creatures can't be blocked this turn.", rule: LastingRuleKind::CantBeBlocked, applies: lasting_rules::every_creature }],
    ..oracle::REVERSE_THE_POLARITY
};
