use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Copy it, except the copy isn't legendary. You may choose new targets for the copy." (CR 707.10, 707.10c, 707.9b): the
/// spell that was cast is the trigger's subject, copied as it last was if it has left the stack (CR 608.2h). A copy of a
/// permanent spell becomes a token as it resolves (CR 707.10f).
fn copy_it_nonlegendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let values = g.copiable_values(spell).nonlegendary();
    g.copy_spell_as(spell, item.controller, true, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        triggered(
            triggers::YOU_CAST_YOUR_SECOND_SPELL,
            copy_it_nonlegendary,
            "Whenever you cast your second spell each turn, copy it, except the copy isn't legendary. You may choose new targets for the copy.",
        ),
    ],
    ..oracle::STORM_OF_SARUMAN
};
