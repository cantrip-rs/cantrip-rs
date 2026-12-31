use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, counter_unless_pays, countered_unless_paid, targets, triggers};
use cantrip_oracle as oracle;

/// "Counter target spell or ability unless its controller pays {3}." (CR 118.12a, 701.6): the controller of the spell or ability
/// is asked; a spell goes through the shared verb, an ability is found on the stack by its serial. With its only target illegal the
/// ability doesn't resolve at all (CR 608.2b).
fn counter_spell_or_ability_unless_pays(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Ability(serial) = item.target(0) else {
        counter_unless_pays(g, item, 0, mana("{3}"))?;
        return Ok(());
    };
    let Some(ability) = g.state().stack.iter().find(|i| i.kind != StackKind::Spell && i.serial == serial).copied() else { return Ok(()) };
    if !g.may_pay_worded(g.item_asker(item, ability.controller), ability.object, cost("{3}"), countered_unless_paid(Target::Ability(serial)))? {
        counter_target_ability(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        // Channel (CR 207.2c): activated from a hand, discarding the card as a cost.
        ability(cost("{2}{U}").and(DISCARD_THIS), counter_spell_or_ability_unless_pays, "Channel \u{2014} {2}{U}, Discard this card: Counter target spell or ability unless its controller pays {3}.")
            .targets(&[targets::SPELL_OR_ABILITY])
            .from(ZoneKind::Hand),
    ],
    ..oracle::MIRRORSHELL_CRAB
};
