use cantrip_api::*;
use cantrip_mechanics::{spent, targets};
use cantrip_oracle as oracle;

/// "Searing Barrage deals 5 damage to target creature." (CR 120.3): nothing at all happens with the target illegal (CR 608.2b).
///
/// "Adamant — If at least three red mana was spent to cast this spell, Searing Barrage deals 3 damage to that creature's controller."
/// (CR 207.2c): as well as the 5, to the player who controls the creature as the spell resolves.
fn hit_the_creature_then_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.damage(item.object, Target::Object(creature), 5);
    if spent::three::<{ Mana::R as u8 }>(g, item.object) {
        g.damage(item.object, Target::Player(controller), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], hit_the_creature_then_its_controller), ..oracle::SEARING_BARRAGE };
