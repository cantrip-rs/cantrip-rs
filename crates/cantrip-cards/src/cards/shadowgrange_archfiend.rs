use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent sacrifices a creature with the greatest power among creatures they control. You gain life
/// equal to the greatest power among creatures sacrificed this way" (CR 603.6a, 701.21a, 101.4, 119.3): the powers are those the
/// creatures last had on the battlefield (CR 608.2h); with nothing sacrificed, or a greatest power below 0, no life is gained (CR 107.1b).
fn each_opponent_sacrifices_then_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let left = greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &opponents)?;
    g.end_sentence();
    let greatest = left.permanents().iter().map(|&creature| targets::power_or_last_known(g, creature)).max().unwrap_or(0);
    effects::gain_life(g, item, greatest.max(0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_opponent_sacrifices_then_gain_life,
        "When this creature enters, each opponent sacrifices a creature with the greatest power among creatures they control. You gain life equal to the greatest power among creatures sacrificed this way.",
    )],
    // "Madness\u{2014}{2}{B}, Pay 8 life."
    madness: Some(mana("{2}{B}")),
    madness_life: 8,
    ..oracle::SHADOWGRANGE_ARCHFIEND
};
