use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature your opponents control." (CR 601.2f, 118.7): counted as the total cost is
/// determined, over the creatures the opponents control as they are now, tokens included; the reduction takes only generic mana.
fn less_for_each_creature_your_opponents_control(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let count: usize = q
        .state()
        .opponents(player)
        .map(|opponent| q.permanents_of(opponent).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count())
        .sum();
    CostDelta::less(count as u32)
}

/// "Create a 0/4 colorless Wall creature token with defender. You gain 4 life." (CR 111.1, 119.3): the token is the colorless
/// Wall with defender, and the life is gained by the spell's controller.
fn create_a_wall_and_gain_four_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WALL_0_4_DEFENDER, 1)?;
    g.end_sentence();
    effects::gain_life_amount::<4>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_wall_and_gain_four_life),
    own_cost_changes: &[less_for_each_creature_your_opponents_control],
    ..oracle::WALL_OFF
};

pub static EXTRA: &[&CardDef] = &[&tokens::WALL_0_4_DEFENDER];
