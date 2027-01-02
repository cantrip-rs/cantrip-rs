use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it, where X is the number of other creatures on the battlefield" (CR 614.1c,
/// 122.1): the creatures on the battlefield other than this one, of any controller, counted as it enters.
fn enters_with_a_counter_for_each_other_creature(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| id != entering.object).collect();
    let creatures = others.into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as i32;
    entering.counters[CounterKind::PlusOne as usize] += creatures;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_other_creature),
    abilities: &[ability(
        cost("{2}{W}").and(remove_counters(CounterKind::PlusOne, 1)),
        tokens::create_a_white_flying_spirit,
        "{2}{W}, Remove a +1/+1 counter from this creature: Create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::CUSTODI_SOULBINDERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
