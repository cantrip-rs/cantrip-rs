use cantrip_api::*;
use cantrip_mechanics::attach::is_equipped;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Jor Kadeen attacks, it gets +X/+X until end of turn, where X is the number of equipped creatures you control. Then if
/// Jor Kadeen's power is 4 or greater, draw a card": X is counted as the ability resolves (CR 608.2c), for every equipped creature
/// the ability's controller controls (CR 301.5a), and Jor Kadeen's power is read after the pump is applied (CR 608.2c). Jor Kadeen
/// is pumped as itself (CR 611.2), so the pump does nothing if it has left the battlefield (CR 608.2b).
fn pump_by_equipped_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipped = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && is_equipped(&*g, id))
        .count() as i32;
    cantrip_mechanics::pump(g, item.object, item.object, equipped, equipped);
    if g.chars(item.object).power.unwrap_or(0) >= 4 {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        pump_by_equipped_then_draw,
        "Whenever Jor Kadeen attacks, it gets +X/+X until end of turn, where X is the number of equipped creatures you control. Then if Jor Kadeen's power is 4 or greater, draw a card.",
    )],
    ..oracle::JOR_KADEEN_FIRST_GOLDWARDEN
};
