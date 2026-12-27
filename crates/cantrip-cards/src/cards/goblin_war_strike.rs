use cantrip_api::*;
use cantrip_mechanics::{damage_target, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Goblin War Strike deals damage to target player or planeswalker equal to the number of Goblins you control." (CR 608.2h,
/// 612.2): counted as this resolves, every Goblin permanent you control, the word read through this spell's text.
fn strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let goblins = permanents_with_subtype_you_control(g, item.controller, goblin) as u32;
    damage_target(g, item, 0, goblins);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], strike), ..oracle::GOBLIN_WAR_STRIKE };
