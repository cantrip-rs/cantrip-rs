use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{choose, commander, effects, select, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Soldier creature token." (CR 111.1.)
fn create_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 1)?;
    Ok(())
}

/// "Put a +1/+1 counter on each of up to two Soldiers you control." (CR 608.2d, 205.3): not targets; chosen as this resolves,
/// the permanents with the type (a word of this text, CR 612.2), a token made by the mode before it among them.
fn counters_on_two_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.words(item.object).subtype(Subtype::Soldier);
    let soldiers: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(soldier)).collect();
    let rule = select::cards(select::up_to(2)).called("Soldier");
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 1), soldiers, rule)?;
    effects::counters_on_each(g, &chosen, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Choose one. If you control a commander, you may choose both instead." (CR 700.2b, 903.3d): asked as the trigger goes on
/// the stack, anybody's commander you control.
static MODAL: ModalDef = modes(&[
    mode(create_a_soldier, "Create a 1/1 white Soldier creature token."),
    mode(counters_on_two_soldiers, "Put a +1/+1 counter on each of up to two Soldiers you control."),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose one. If you control a commander, you may choose both instead. \u{2022} Create a 1/1 white Soldier creature token. \u{2022} Put a +1/+1 counter on each of up to two Soldiers you control.",
    )],
    ..oracle::SOLDIER_MILITARY_PROGRAM
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
