use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_on_the_battlefield, targets};
use cantrip_oracle as oracle;

/// "Profane Prayers deals X damage to any target and you gain X life, where X is the number of Clerics on the battlefield" (CR 120.3,
/// 119.3, 608.2h): X is counted as the spell resolves, over every Cleric on the battlefield whoever controls it, the word Cleric read
/// through the spell's own words (CR 612.2).
fn damage_any_target_and_gain_for_each_cleric_on_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cleric = g.words(item.object).subtype(Subtype::Cleric);
    let clerics = permanents_with_subtype_on_the_battlefield(g, cleric) as u32;
    effects::damage_target_and_gain_life(g, item, clerics, clerics as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], damage_any_target_and_gain_for_each_cleric_on_the_battlefield),
    ..oracle::PROFANE_PRAYERS
};
