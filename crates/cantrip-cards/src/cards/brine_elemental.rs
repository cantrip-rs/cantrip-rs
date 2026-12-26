use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "Each opponent skips their next untap step" (CR 614.10, 102.2): a skip for each of them, used up by that player's own next untap step.
fn each_opponent_skips_their_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.skip_next(item, opponent, SkippedPart::UntapStep);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{5}{U}{U}")), "Morph {5}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        each_opponent_skips_their_next_untap_step,
        "When this creature is turned face up, each opponent skips their next untap step.",
    )],
    ..oracle::BRINE_ELEMENTAL
};
