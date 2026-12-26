use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−8: Put three +1/+1 counters on each creature you control. Those creatures gain trample until end of turn." The creatures there as the
/// ability resolves; one that got no counter still gains trample.
fn counters_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 3);
    instruction(g, |g| {
        for creature in creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Haste]).0 }>,
            "+2: Creatures you control get +1/+1 and gain haste until end of turn.",
        ),
        ability(loyalty(-3), effects::damage_first_target::<3>, "\u{2212}3: Domri deals 3 damage to any target.").targets(&[targets::ANY]),
        ability(loyalty(-8), counters_and_trample, "\u{2212}8: Put three +1/+1 counters on each creature you control. Those creatures gain trample until end of turn."),
    ],
    ..oracle::DOMRI_CITY_SMASHER
};
