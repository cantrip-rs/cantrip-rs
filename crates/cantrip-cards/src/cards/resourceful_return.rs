use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. If you control an artifact, draw a card" (CR 608.2c): whether you
/// control an artifact is checked as it resolves, after the return. A spell whose only target has become illegal does nothing at all
/// (CR 608.2b), so there is no draw then.
fn return_then_draw_if_you_control_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() {
        return Ok(());
    }
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if artifacts_you_control(g, item.controller) >= 1 {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_draw_if_you_control_an_artifact),
    ..oracle::RESOURCEFUL_RETURN
};
