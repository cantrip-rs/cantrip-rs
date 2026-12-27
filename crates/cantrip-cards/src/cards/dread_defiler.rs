use cantrip_api::*;
use cantrip_mechanics::{devoid, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses life equal to the exiled card's power" (CR 602.2b, 608.2h): the power of the creature card the cost exiled,
/// as it last existed; a power of 0 or less loses no life (CR 119.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let power = g.cost_objects(item).first().map_or(0, |&card| targets::power_or_last_known(g, card));
    if power > 0 {
        g.lose_life(opponent, power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{3}{C}").and(exile_from_graveyard_of(1, targets::filters::creature)),
        effect,
        "{3}{C}, Exile a creature card from your graveyard: Target opponent loses life equal to the exiled card's power.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DREAD_DEFILER
};
