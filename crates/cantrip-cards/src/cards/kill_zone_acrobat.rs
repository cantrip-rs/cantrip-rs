use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, select};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature or artifact. If you do, this creature gains flying until end of turn." (CR 608.2c-d, 701.21a,
/// 702.9a, 611.2a): the sacrifice is chosen as the ability resolves and may be declined; the flying comes only if a permanent was
/// actually sacrificed.
fn sacrifice_to_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_or_artifact_permanents(select::up_to(1)))?.is_empty() {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Flying);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        sacrifice_to_gain_flying,
        "Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gains flying until end of turn.",
    )],
    ..oracle::KILL_ZONE_ACROBAT
};
