use cantrip_api::*;
use cantrip_mechanics::commander;
use cantrip_oracle as oracle;

/// "Put your commander into your hand from the command zone. Then you lose 3 life for each soul counter on this artifact" (CR 903.3d,
/// 119.3): the soul counter is put as the cost, so it is among those counted. Only a commander in the command zone moves (the ruling).
fn your_commander_to_hand_then_lose_three_for_each_soul(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    commander::return_your_commander_to_hand(g, item)?;
    g.end_sentence();
    let souls = g.obj(item.object).counters(CounterKind::Soul).max(0);
    g.lose_life(item.controller, 3 * souls);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(put_counters(CounterKind::Soul, 1)),
        your_commander_to_hand_then_lose_three_for_each_soul,
        "{T}, Put a soul counter on this artifact: Put your commander into your hand from the command zone. Then you lose 3 life for each soul counter on this artifact.",
    )],
    ..oracle::NETHERBORN_ALTAR
};
