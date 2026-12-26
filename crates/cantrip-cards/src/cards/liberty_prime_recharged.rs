use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "Whenever Liberty Prime attacks or blocks, sacrifice it unless you pay {E}{E} (two energy counters)." (CR 603.2, 118.12a, 701.21a,
/// 107.14): the controller pays two energy as the trigger resolves, or Liberty Prime is sacrificed.
fn sacrifice_unless_pay_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, Cost::pay_energy(2))
}

/// "{2}, {T}, Sacrifice an artifact: You get {E}{E} and draw a card." (CR 602.2, 107.14, 121.1): the energy is got and the card drawn
/// as the ability resolves.
fn get_two_energy_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, 2);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS_OR_BLOCKS,
            sacrifice_unless_pay_two_energy,
            "Whenever Liberty Prime attacks or blocks, sacrifice it unless you pay {E}{E} (two energy counters).",
        ),
        ability(
            cost("{2}, {T}").and(sacrifice(1, targets::filters::artifact)),
            get_two_energy_and_draw,
            "{2}, {T}, Sacrifice an artifact: You get {E}{E} and draw a card.",
        ),
    ],
    ..oracle::LIBERTY_PRIME_RECHARGED
};
