use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target creature. If you don't control a Human, you lose life equal to that creature's toughness." (CR 608.2c, 608.2h): the
/// toughness is the creature's as it last existed on the battlefield; whether you control a Human, a permanent of any type, is
/// asked once it is gone, so exiling your only Human costs you the life.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let toughness = g.chars(creature).toughness.unwrap_or(0);
    g.exile(creature);
    g.end_sentence();
    let human = g.words(item.object).subtype(Subtype::Human);
    if !g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).has_subtype(human)) {
        g.lose_life(item.controller, toughness);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::DIRE_TACTICS
};
