use cantrip_api::*;
use cantrip_mechanics::nonbasic_lands_controlled;
use cantrip_oracle as oracle;

/// "Price of Progress deals damage to each player equal to twice the number of nonbasic lands that player controls."
/// (CR 120.3, 608.2h): each player's own count as it resolves, dealt to every player at once; 0 is no damage (CR 120.8).
fn price(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> =
        g.state().apnap().map(|p| (item.object, Target::Player(p), 2 * count_u32(nonbasic_lands_controlled(g, p)))).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], price), ..oracle::PRICE_OF_PROGRESS };
