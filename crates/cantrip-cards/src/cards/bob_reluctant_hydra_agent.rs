use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2 life and you gain 2 life." (CR 506.5,
/// 608.2c). "If you do" asks whether the return was begun, wherever Bob ended up (CR 118.12; `effects::moved_this_way`): put into the
/// command zone as a commander (CR 903.9b) he still drains, and gone before the ability resolves (CR 400.7) he does not.
fn return_him_then_drain_2_if_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = effects::moved_this_way(g, &[item.object], |g| {
        g.return_to_hand(&[item.object]);
    });
    if returned.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    effects::each_opponent_loses_life_you_gain_life::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::this_attacks_alone),
        return_him_then_drain_2_if_you_do,
        "Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::BOB_RELUCTANT_HYDRA_AGENT
};
