use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{tokens, trample_until_end_of_turn, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Bosco enters, create a Food token for each legendary creature you control" (CR 111.1, 111.10b): made together, the
/// count read as the ability resolves (CR 608.2h), Bosco himself among the legendary creatures counted.
fn a_food_for_each_legendary_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && c.supertypes.legendary
        })
        .count() as u32;
    tokens::create(g, item.controller, &tokens::FOOD, n)?;
    Ok(())
}

/// "Put two +1/+1 counters on Bosco. He gains trample until end of turn" (CR 122.1, 611.2a): nothing happens if he has left the
/// battlefield, since the counters and the trample go on the object that is Bosco.
fn two_counters_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, 2);
        trample_until_end_of_turn(g, item.object, item.object);
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, a_food_for_each_legendary_creature, "When Bosco enters, create a Food token for each legendary creature you control. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        ability(
            cost("{2}{G}").and(Cost::sacrifice(1, filters::food)),
            two_counters_and_trample,
            "{2}{G}, Sacrifice a Food: Put two +1/+1 counters on Bosco. He gains trample until end of turn.",
        ),
    ],
    ..oracle::BOSCO_JUST_A_BEAR
};
