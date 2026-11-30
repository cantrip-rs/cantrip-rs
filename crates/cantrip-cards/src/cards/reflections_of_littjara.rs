use cantrip_api::*;
use cantrip_mechanics::chosen_type;
use cantrip_oracle as oracle;

/// "Copy that spell." The text gives no new targets, so the copy keeps the spell's (CR 707.10). It is not cast, so it sets nothing
/// off (CR 707.10), and a copy of a permanent spell becomes a token as it resolves (CR 608.3f).
fn copy_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    g.copy_spell(spell, item.controller, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, chosen_type::you_cast_chosen_type),
        copy_that_spell,
        "Whenever you cast a spell of the chosen type, copy that spell. (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::REFLECTIONS_OF_LITTJARA
};
