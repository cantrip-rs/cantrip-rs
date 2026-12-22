use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, greatest_power, zone_cast_from};
use cantrip_oracle as oracle;

/// "The greatest power among creatures you controlled as you cast this spell" (CR 601.2i, the ruling: "determined only once, as you
/// cast"): kept in the cast's record. A negative greatest power draws nothing (CR 107.1b).
fn greatest_power_as_cast(q: &dyn Query, asker: &Asker) -> u32 {
    greatest_power::among_creatures_you_control(q, asker.controller).max(0) as u32
}

/// "Draw X cards ... If this spell was cast from exile, you gain twice X life." Any cast from exile counts, foretold or not. X is 0
/// for a copy, which was not cast (CR 707.10), and for the new controller of a spell taken over on the stack, who didn't cast it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().cast_of(item.object).filter(|cast| cast.player == item.controller).map_or(0, |cast| cast.fact);
    effects::draw(g, item, x)?;
    if zone_cast_from(g, item.object) == Some(ZoneKind::Exile) {
        effects::gain_life(g, item, 2 * x as i32)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{4}{G}")),
    cast_fact: Some(greatest_power_as_cast),
    ..oracle::LIFESTREAMS_BLESSING
};
