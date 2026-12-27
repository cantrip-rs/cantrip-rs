use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "{1}{C}: Target opponent exiles the top card of their library. If it's a land card, you may return this creature to its owner's
/// hand." (CR 701.13a, 400.3, 608.2b): nothing if the target is no longer an opponent (CR 608.2b), and nothing if the library is empty.
/// The top card is exiled; only a land that really reached exile lets its controller return this creature, asked only while it is
/// still the object that activated the ability (CR 400.7).
fn opponent_exiles_top_then_may_return_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(&top) = g.state().zone(Zone::library(opponent)).first() else { return Ok(()) };
    let exiled = g.exile(top);
    if g.obj(exiled).zone.is(ZoneKind::Exile) && g.chars(exiled).is(CardType::Land) {
        effects::may_return_this_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{1}{C}"),
        opponent_exiles_top_then_may_return_this,
        "{1}{C}: Target opponent exiles the top card of their library. If it's a land card, you may return this creature to its owner's hand.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DIMENSIONAL_INFILTRATOR
};
