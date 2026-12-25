use cantrip_api::*;
use cantrip_mechanics::{attractions, targets};
use cantrip_oracle as oracle;

/// "Target creature gains flying until end of turn, or until any player rolls a 1, whichever comes first." The effect ends as a
/// die of any player, of any number of sides, comes to 1 (CR 611.2a, 706.2).
fn gains_flying_until_a_one_is_rolled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurnOrRolled(1));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        gains_flying_until_a_one_is_rolled,
        "Visit — Target creature gains flying until end of turn, or until any player rolls a 1, whichever comes first.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DROP_TOWER
};
