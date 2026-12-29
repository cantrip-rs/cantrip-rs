use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Vicious Rumors deals 1 damage to each opponent. Each opponent discards a card, then mills a card. You gain 1 life." Run in that
/// order on resolution (CR 608.2c).
fn damage_discard_mill_and_gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_n::<1>(g, item)?;
    g.end_sentence();
    effects::each_opponent_discards_a_card(g, item)?;
    g.end_sentence();
    effects::each_opponent_mills::<1>(g, item)?;
    g.end_sentence();
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage_discard_mill_and_gain_one),
    ..oracle::VICIOUS_RUMORS
};
