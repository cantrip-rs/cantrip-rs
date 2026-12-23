use cantrip_api::*;
use cantrip_mechanics::{earthbend, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Toph enters, earthbend X, where X is the amount of mana spent to cast her" (CR 701.66a, 608.2h): the mana spent on
/// the spell that became Toph, read from the object as it entered.
fn earthbend_for_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).spent.total() as i32;
    earthbend::earthbend_target(g, item, 0, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        earthbend_for_mana_spent,
        "When Toph enters, earthbend X, where X is the amount of mana spent to cast her.",
    )
    .targets(&[earthbend::TARGET])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_land_creatures,
        statics::have_double_strike,
        "Land creatures you control have double strike.",
    )],
    delayed: &[earthbend::RETURN],
    ..oracle::TOPH_GREATEST_EARTHBENDER
};
