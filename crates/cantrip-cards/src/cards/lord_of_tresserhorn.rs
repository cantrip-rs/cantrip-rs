use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, regenerate, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "When Lord of Tresserhorn enters, you lose 2 life, you sacrifice two creatures, and target opponent draws two cards" (CR 119.3,
/// 701.21a, 121.1, 608.2b): the controller loses 2 life and sacrifices two creatures of their choice (Lord of Tresserhorn itself
/// may be one, and is when they have no two others), and the target opponent draws two cards if they are still a legal target.
fn lose_two_sacrifice_two_creatures_and_target_opponent_draws_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    sacrifice_chosen(g, item.controller, item.object, 2, |c| c.is(CardType::Creature))?;
    effects::target_player_draws(g, item, 0, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            lose_two_sacrifice_two_creatures_and_target_opponent_draws_two,
            "When Lord of Tresserhorn enters, you lose 2 life, you sacrifice two creatures, and target opponent draws two cards.",
        )
        .targets(&[targets::OPPONENT]),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate Lord of Tresserhorn."),
    ],
    ..oracle::LORD_OF_TRESSERHORN
};
