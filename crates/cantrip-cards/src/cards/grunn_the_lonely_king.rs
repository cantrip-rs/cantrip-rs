use cantrip_api::*;
use cantrip_mechanics::kicker::enters_with_plus_one_counters_if_kicked;
use cantrip_mechanics::{double, triggers};
use cantrip_oracle as oracle;

/// "Double its power and toughness until end of turn" (CR 701.10a-c), its values as this resolves; a Grunn that has left is
/// not doubled.
fn double_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        double::power_and_toughness(g, item.object, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    enters: Some(enters_with_plus_one_counters_if_kicked::<5>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS_ALONE,
        double_it,
        "Whenever Grunn attacks alone, double its power and toughness until end of turn.",
    )],
    ..oracle::GRUNN_THE_LONELY_KING
};
