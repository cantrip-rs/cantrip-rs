use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Giant's Ire deals 4 damage to target player or planeswalker." (CR 120.3), then "If you control a Giant, draw a card." The check is
/// made as the spell resolves (CR 608.2c). Nothing happens when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<4>(g, item)?;
    g.end_sentence();
    if you_control_a::<{ lands::sub(Subtype::Giant) }>(g, &g.item_asker(item, item.controller)) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effect), ..oracle::GIANTS_IRE };
