use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

fn creature_spell_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Copy target creature spell you control, except it isn't legendary if the spell is legendary." (CR 707.10, 707.9b): the
/// copy keeps the choices made for the spell (CR 707.10) and becomes a token as it resolves (CR 707.10f).
fn copy_not_legendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(spell).nonlegendary();
    g.copy_spell_as(spell, item.controller, false, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(creature_spell_you_control)], copy_not_legendary), ..oracle::DOUBLE_MAJOR };
