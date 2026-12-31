use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain X life if {G} was spent to cast this spell and X life if {W} was spent to cast this spell. (Do both if {G}{W} was
/// spent.)" (CR 601.2h, 106.1b): the mana spent is read from the spell as it resolves, and each colour spent gives X life.
fn gain_x_for_each_colour_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.obj(item.object).spent;
    let mut life = 0;
    if spent.get(Mana::G) >= 1 {
        life += item.x as i32;
    }
    if spent.get(Mana::W) >= 1 {
        life += item.x as i32;
    }
    g.gain_life(item.controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gain_x_for_each_colour_spent), ..oracle::DAWNGLOW_INFUSION };
