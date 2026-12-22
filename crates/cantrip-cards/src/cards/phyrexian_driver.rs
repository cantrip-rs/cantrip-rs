use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, other Mercenary creatures get +1/+1 until end of turn." (CR 603.2, 611.2c): every creature on the
/// battlefield but this one with the creature type the Driver's text names Mercenary (CR 205.3m, read through its words, CR
/// 612.2), whoever controls it, gets +1/+1 as the trigger resolves, and none that enters later. A noncreature Mercenary gets
/// nothing.
fn other_mercenary_creatures_get_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    let mercenary = g.words(me).subtype(Subtype::Mercenary);
    effects::pump_creatures_where(g, me, |q, id| id != me && q.chars(id).has_subtype(mercenary), 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        other_mercenary_creatures_get_1,
        "When this creature enters, other Mercenary creatures get +1/+1 until end of turn.",
    )],
    ..oracle::PHYREXIAN_DRIVER
};
