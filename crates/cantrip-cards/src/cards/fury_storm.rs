use cantrip_api::*;
use cantrip_mechanics::{commander, copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies." (CR
/// 707.10, 903.8): counted as the ability resolves, so a cast in response counts.
fn copy_for_each_commander_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = commander::times_cast_from_the_command_zone(&*g, item.controller);
    g.copy_spell_times(item.object, item.controller, true, times)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], copy::copy_target_spell),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_for_each_commander_cast,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.",
    )],
    ..oracle::FURY_STORM
};
