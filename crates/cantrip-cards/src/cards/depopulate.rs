use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player who controls a multicolored creature draws a card. Then destroy all creatures." (CR 101.4, 121.1, 608.2c): in turn
/// order from the active player, each player who controls a creature of two or more colors (CR 105.2) draws one, judged as the spell
/// resolves; only then is every creature destroyed. A player who controls only colorless or one-colored creatures draws nothing.
fn each_player_with_a_multicolored_creature_draws_then_destroy_all_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let drawers: Vec<PlayerId> = players
        .into_iter()
        .filter(|&who| g.permanents_of(who).into_iter().any(|id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.0.count_ones() >= 2))
        .collect();
    for who in drawers {
        g.draw(who, 1);
    }
    g.end_sentence();
    effects::destroy_all_creatures(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_with_a_multicolored_creature_draws_then_destroy_all_creatures),
    ..oracle::DEPOPULATE
};
