use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Marath enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it" (CR 614.1c, 601.2h): every
/// mana of the payment counts, and a Marath put onto the battlefield without being cast, or a copy of the spell (CR 707.10), had
/// nothing spent and enters with none.
fn enters_with_counters_for_the_mana_spent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += g.obj(entering.object).spent.total() as i32;
    Ok(())
}

/// "Put X +1/+1 counters on target creature. X can't be 0." (CR 122.1, 608.2h): X is the number of counters removed as the cost.
fn put_x_counters_on_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    Ok(())
}

/// "Marath deals X damage to any target. X can't be 0." (CR 120.3, 608.2h): the source is Marath, and X the counters it lost.
fn marath_deals_x_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    g.damage_together(&[(item.object, target, item.x)]);
    Ok(())
}

/// "Create an X/X green Elemental creature token. X can't be 0." (CR 111.3, 111.4): the token is X/X as it is made (CR 707.2), so it
/// is never a 0/0 for a moment.
fn create_an_x_x_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as i32;
    tokens::create_sized(g, item.object, item.controller, &tokens::ELEMENTAL_X_X_GREEN, (x, x), 1)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(put_x_counters_on_target_creature, "Put X +1/+1 counters on target creature. X can't be 0.").targets(&[targets::CREATURE]),
    mode(marath_deals_x_damage, "Marath deals X damage to any target. X can't be 0.").targets(&[targets::ANY]),
    mode(create_an_x_x_elemental, "Create an X/X green Elemental creature token. X can't be 0."),
]);

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_counters_for_the_mana_spent),
    abilities: &[modal_ability(
        cost("{X}").and(remove_any_number_of_counters(CounterKind::PlusOne)),
        &MODAL,
        "{X}, Remove X +1/+1 counters from Marath: Choose one \u{2014}\n\u{2022} Put X +1/+1 counters on target creature. X can't be 0.\n\u{2022} Marath deals X damage to any target. X can't be 0.\n\u{2022} Create an X/X green Elemental creature token. X can't be 0.",
    )
    .x_cant_be_zero()],
    ..oracle::MARATH_WILL_OF_THE_WILD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_X_X_GREEN];
