use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Whenever enchanted land becomes tapped, its controller mills three cards" (CR 701.17a, 608.2h): the land's controller, as
/// it was when the trigger resolves or last existed.
fn its_controller_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(land) = item.subject.object() {
        g.mill(g.controller(land), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(ATTACHED_PERMANENT_BECOMES_TAPPED, its_controller_mills_three, "Whenever enchanted land becomes tapped, its controller mills three cards.")],
    ..oracle::CHRONIC_FLOODING
};
