use cantrip_api::*;
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::{counter_target_spell_or_ability, countered_unless_paid, targets};
use cantrip_oracle as oracle;

/// "Counter target spell or ability unless its controller pays {3}" (CR 701.6a, 118.12a): the controller of the spell, or of
/// the ability on the stack, is asked and may make mana for it while asked; if they don't pay, it is countered.
fn counter_target_spell_or_ability_unless_pays_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = item.target(0);
    let ability = g.state().stack.iter().find(|i| target == Target::Ability(i.serial)).map(|i| (i.controller, i.object));
    let Some((payer, source)) = ability.or_else(|| targets::object(g, item, 0).map(|spell| (g.controller(spell), spell))) else { return Ok(()) };
    let paid = g.may_pay_worded(g.item_asker(item, payer), source, Cost::mana(generic(3)), countered_unless_paid(target))?;
    if !paid {
        counter_target_spell_or_ability(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        ability(cost("{2}{U}").and(DISCARD_THIS), counter_target_spell_or_ability_unless_pays_3, "Channel — {2}{U}, Discard this card: Counter target spell or ability unless its controller pays {3}.")
            .targets(&[targets::SPELL_OR_ABILITY])
            .from(ZoneKind::Hand),
    ],
    ..oracle::MIRRORSHELL_CRAB
};
