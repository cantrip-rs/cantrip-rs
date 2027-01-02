use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals damage equal to the number of Giants you control to each non-Giant creature" (CR 120.3,
/// 608.2h): the Giants are counted as the ability resolves, this creature included, and the damage is dealt to every creature
/// that is not a Giant, on either side, all at once. The word "Giant" is read through this creature's text (CR 612.2). Zero
/// Giants deal nothing.
fn damage_each_non_giant_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let giant = g.words(item.object).subtype(Subtype::Giant);
    let amount = permanents_with_subtype_you_control(g, item.controller, giant) as u32;
    if amount > 0 {
        effects::damage_each_creature_where(g, item, amount, |q, id| !q.chars(id).has_subtype(giant));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_each_non_giant_creature,
        "When this creature enters, it deals damage equal to the number of Giants you control to each non-Giant creature.",
    )],
    ..oracle::THUNDERCLOUD_SHAMAN
};
