use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Call Forth the Tempest deals damage to each creature your opponents control equal to the total mana value of other spells
/// you've cast this turn" (CR 120.3, 608.2c): the spells you cast this turn other than this one, each at its mana value as it
/// was cast (CR 202.3e), cascaded ones included (they are cast, CR 601.2i), counted as it resolves. Cascade, cascade is two
/// triggers, on cast.
fn deal_total_mana_value_to_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let total: u32 = g.history().casts_by(you).filter(|c| c.spell != item.object).map(|c| c.value(&*g)).sum();
    effects::damage_each_creature_opponents_control(g, item, total);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE, triggers::CASCADE],
    spell: spell(&[], deal_total_mana_value_to_their_creatures),
    ..oracle::CALL_FORTH_THE_TEMPEST
};
