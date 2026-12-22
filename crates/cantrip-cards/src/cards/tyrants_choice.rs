use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, vote};
use cantrip_oracle as oracle;

/// "If death gets more votes, each opponent sacrifices a creature of their choice. If torture gets more votes or the vote is
/// tied, each opponent loses 4 life."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        return each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature));
    }
    g.each_opponent_loses_life(item.controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["death", "torture"], ..oracle::TYRANTS_CHOICE };
