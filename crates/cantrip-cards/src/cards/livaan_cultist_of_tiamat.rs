use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn, where X is that spell's mana value."
/// X is read as the ability resolves; a spell that has left the stack by then is asked as it last was there (CR 608.2h). Nothing
/// happens if the target is no longer legal (CR 608.2b).
fn target_creature_gets_x_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST_ABOUT_IT,
        target_creature_gets_x_power,
        "Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn, where X is that spell's mana value.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::LIVAAN_CULTIST_OF_TIAMAT
};
