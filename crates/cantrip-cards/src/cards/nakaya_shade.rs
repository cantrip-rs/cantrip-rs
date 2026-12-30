use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

/// "This creature gets +1/+1 until end of turn unless any player pays {2}" (CR 118.12a, 611.2a): each player may pay {2} in turn
/// order (CR 101.4); the creature gets +1/+1 only if no player does.
fn pump_unless_any_player_pays(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::any_player_pays(g, item, cost("{2}"), &PAY_QUESTION)? {
        cantrip_mechanics::pump(g, item.object, item.object, 1, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), pump_unless_any_player_pays, "{B}: This creature gets +1/+1 until end of turn unless any player pays {2}.")],
    ..oracle::NAKAYA_SHADE
};
