use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Clash with an opponent. If you win, you gain life equal to that creature's toughness." (CR 701.8,
/// 701.30, 608.2h): its toughness as it last was on the battlefield, or as it is if it wasn't destroyed; the clash comes either way.
fn destroy_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = cantrip_mechanics::destroy_target(g, item, 0) else { return Ok(()) };
    if clash::with_an_opponent(g, item)?.won {
        effects::gain_life_equal_to_toughness_of(g, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], destroy_and_clash), ..oracle::WEED_STRANGLE };
