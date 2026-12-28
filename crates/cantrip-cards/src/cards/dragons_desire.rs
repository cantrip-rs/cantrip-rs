use cantrip_api::*;
use cantrip_mechanics::artifacts_your_opponents_control;
use cantrip_oracle as oracle;

/// "Add {R} for each artifact your opponents control." (CR 106.4, 608.2h): one red mana for each artifact the opponents of the
/// spell's controller control as it resolves, possibly none, all of it added at once. Each opponent's permanents are counted, and
/// the spell's controller's own artifacts are not.
fn add_red_for_each_artifact_your_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = artifacts_your_opponents_control(g, item.controller);
    g.add_mana(item.controller, Mana::R, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], add_red_for_each_artifact_your_opponents_control), ..oracle::DRAGONS_DESIRE };
