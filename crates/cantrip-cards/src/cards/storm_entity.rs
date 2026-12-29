use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each other spell cast this turn." (CR 614.1c, 122.6): every player's spells
/// count, this creature's own cast left out. One that enters without being cast leaves none out.
fn enters_with_a_counter_for_each_other_spell_cast_this_turn(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let own = history::cast_of(g, entering.object).map(|cast| cast.spell);
    let others = g.history().casts().filter(|cast| Some(cast.spell) != own).count();
    entering.counters[CounterKind::PlusOne as usize] += others as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_other_spell_cast_this_turn),
    ..oracle::STORM_ENTITY
};
