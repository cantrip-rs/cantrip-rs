use cantrip_api::*;
use cantrip_mechanics::{pump, radiance, targets};
use cantrip_oracle as oracle;

/// "Untap target creature and each other creature that shares a color with it. Those creatures get +2/+0 until end of turn." (CR
/// 701.26b, 611.2c): "those creatures" are the same ones, whether or not they were tapped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = radiance::affected(g, item, CardType::Creature);
    g.untap_together(&creatures);
    instruction(g, |g| {
        for &id in &creatures {
            pump(g, item.object, id, 2, 0);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::RALLY_THE_RIGHTEOUS };
