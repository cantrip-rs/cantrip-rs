use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, equip, equipped_creature_cant_be_blocked};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Attach it to target creature you control. That creature gains shroud until end of turn." If the target is no longer legal
/// the whole ability does nothing (CR 608.2b); otherwise the creature gains shroud whether or not the Costume is still there
/// to be attached (CR 400.7), for the rest of the turn (CR 611.2a).
fn attach_and_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach_to_target(g, item)?;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Shroud);
    Ok(())
}

/// Flash is a core keyword read from its characteristics. "Equipped creature can't be blocked." has no "has", so it is a
/// rule of the Costume's (CR 113.1a, 509.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            attach_and_shroud,
            "When this Equipment enters, attach it to target creature you control. That creature gains shroud until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{3}"), "Equip {3}"),
    ],
    block_rules: &[equipped_creature_cant_be_blocked],
    ..oracle::SILVER_SHROUD_COSTUME
};
