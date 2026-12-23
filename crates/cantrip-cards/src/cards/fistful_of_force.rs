use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Clash with an opponent. If you win, that creature gets an additional +2/+2 and gains
/// trample until end of turn" (CR 611.2a, 701.30). The second bonus is for the creature only if it is still the target (CR 608.2b).
fn pump_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    if clash::with_an_opponent(g, item)?.won {
        effects::target_creature_gets_and_gains(g, item, 2, 2, Keyword::Trample)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_clash), ..oracle::FISTFUL_OF_FORCE };
