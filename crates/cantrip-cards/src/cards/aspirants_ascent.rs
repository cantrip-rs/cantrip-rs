use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +1/+3 and gains flying and toxic 1." One sentence of continuous effects on the target
/// (CR 611.2a); nothing if the target is no longer legal (CR 608.2b). The toxic 1 is a continuous effect of the resolving spell (CR 702.164a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    // One sentence about one creature (CR 608.2c): the state triggers see the pump, flying and toxic done together.
    instruction(g, |g| {
        pump(g, item.object, creature, 1, 3);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
        g.add_effect(item.object, creature, EffectKind::Toxic(1), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::ASPIRANTS_ASCENT };
