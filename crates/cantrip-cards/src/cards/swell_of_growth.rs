use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. You may put a land card from your hand onto the battlefield." (CR 611.2a): the
/// spell's controller chooses as it resolves (CR 608.2d), and the land is put there, not played (CR 305.4). If the target is no longer
/// legal, nothing happens, the land included (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    hand::may_put_onto_battlefield(g, item.controller, item.object, |chars| chars.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::SWELL_OF_GROWTH };
