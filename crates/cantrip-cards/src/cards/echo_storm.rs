use cantrip_api::*;
use cantrip_mechanics::{commander, copy, targets, triggers};
use cantrip_oracle as oracle;

fn copy_for_each_commander_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = commander::times_cast_from_the_command_zone(g, item.controller);
    g.copy_spell_times(item.object, item.controller, true, times)?;
    Ok(())
}

/// "When you cast this spell, copy it for each time you've cast your commander from the command zone this game" (CR 903.8, 707.10),
/// counted as the trigger resolves; the copies are not cast, and happen though the spell itself has been countered. The spell is
/// "create a token that's a copy of target artifact" (CR 707.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], copy::create_token_copy_of_target),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_for_each_commander_cast,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.",
    )],
    ..oracle::ECHO_STORM
};
