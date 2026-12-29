use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy it for each kind of counter among permanents you control. You may choose new targets for the copies." (CR 122.1, 707.10,
/// 707.10c): the kinds counted as the ability resolves (CR 608.2h), each once however many counters of it there are and on however many
/// permanents.
fn copy_for_each_kind_of_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    let kinds = CounterKind::ALL.iter().filter(|&&kind| permanents.iter().any(|&id| g.obj(id).counters(kind) > 0)).count();
    g.copy_spell_times(item.object, item.controller, true, kinds as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::return_first_target_to_hand),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_for_each_kind_of_counter,
        "When you cast this spell, copy it for each kind of counter among permanents you control. You may choose new targets for the copies.",
    )],
    ..oracle::STORM_OF_FORMS
};
