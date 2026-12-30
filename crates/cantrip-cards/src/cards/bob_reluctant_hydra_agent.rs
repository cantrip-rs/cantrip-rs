use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2 life and you gain 2 life." (CR 506.5,
/// CR 400.7). The return is the first sentence; the drain happens only if Bob actually went to his owner's hand, so nothing is drained
/// if he was already gone (CR 608.2b). Bob is the object the trigger is about, and it is an attack declared alone, so blockers come
/// after the return.
fn return_him_then_drain_2_if_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = g.return_to_hand(&[item.object]);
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
