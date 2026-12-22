use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Flip a coin. If you win the flip, Winter Sky deals 1 damage to each creature and each player. If you lose the flip, each
/// player draws a card." (CR 705.1, 120.3, 121.1).
fn flip_then_damage_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        effects::damage_each_creature_and_player_n(g, item, 1);
        Ok(())
    } else {
        effects::each_player_draws_a_card(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], flip_then_damage_or_draw), ..oracle::WINTER_SKY };
