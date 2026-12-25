use cantrip_api::*;
use cantrip_mechanics::{greatest_power::among_creatures_you_control};
use cantrip_oracle as oracle;

/// "Target spell or ability with one or more targets" (CR 115.1): any item on the stack that was announced with a target; an
/// optional target not chosen is none (CR 601.2c).
fn has_a_target(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let stack = &q.state().stack;
    let targeted = |item: &StackItem| q.state().targets(item).iter().any(|&target| target != Target::None);
    match t {
        Target::Object(id) => stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id && targeted(i)),
        Target::Ability(serial) => stack.iter().any(|i| i.kind != StackKind::Spell && i.serial == serial && targeted(i)),
        _ => false,
    }
}

/// "Roll a d20 and add the greatest power among creatures you control. 1—14 | You may choose new targets for that spell or ability.
/// 15+ | You may choose new targets for that spell or ability. Then copy it. You may choose new targets for the copy." (CR 706.2,
/// 115.7d, 707.10c): the copy is made after the new targets are chosen, so it starts with them. A greatest power below 0 is
/// added as it is (CR 107.1b), and a result below 1 is on no row of the table.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let greatest = among_creatures_you_control(g, you);
    let result = g.roll_die_modified(you, 20, greatest).result;
    if result < 1 {
        return Ok(());
    }
    g.choose_new_targets(item.target(0), you)?;
    if result >= 15 {
        match item.target(0) {
            Target::Object(spell) => {
                g.copy_spell(spell, you, true)?;
            }
            ability => {
                g.copy_ability(ability, you, true)?;
            }
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(has_a_target)], effect), ..oracle::WYLLS_REVERSAL };
