use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 2, then draw a card. If this spell was kicked, you may put a land card from your hand onto the battlefield." The scry
/// is done in full and the draw follows (CR 701.22, 121.1); a kicked spell then asks, once, for an "up to one" land card of the
/// hand, the card just drawn among them (CR 608.2c, 608.2d). Putting a land onto the battlefield is not playing it (CR 305.4).
fn joint_exploration(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_then_draw::<2>(g, item)?;
    if item.kicked > 0 {
        effects::may_put_a_land_from_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    spell: spell(&[], joint_exploration),
    ..oracle::JOINT_EXPLORATION
};
