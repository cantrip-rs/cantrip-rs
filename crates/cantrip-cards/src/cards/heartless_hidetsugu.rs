use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Heartless Hidetsugu deals damage to each player equal to half that player's life total, rounded down." (CR 120.3,
/// 107.1a, 101.4): each half is of the life its player has as this resolves, and the damage is dealt to all at once. A life
/// total of zero or less has no half (CR 107.1b).
fn deals_half_their_life_to_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .apnap()
        .map(|p| (item.object, Target::Player(p), g.state().player(p).life.max(0) as u32 / 2))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        deals_half_their_life_to_each_player,
        "{T}: Heartless Hidetsugu deals damage to each player equal to half that player's life total, rounded down.",
    )],
    ..oracle::HEARTLESS_HIDETSUGU
};
