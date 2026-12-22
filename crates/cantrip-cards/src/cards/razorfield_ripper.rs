use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_OR_EQUIPPED_CREATURE_ATTACKS;
use cantrip_mechanics::{pump, reconfigure};
use cantrip_oracle as oracle;

/// "Pay {2} or {E}{E}{E}" (CR 107.14, 601.2b): the two ways of paying either half of reconfigure.
const RECONFIGURE: &[ExtraCost] = &[
    ExtraCost { text: "Pay {2}", cost: Cost::mana(mana("{2}")) },
    ExtraCost { text: "Pay {E}{E}{E}", cost: Cost::pay_energy(3) },
];

/// "You get {E}, then it gets +X/+X until end of turn, where X is the amount of {E} you have" (CR 107.14, 608.2h): the attacking
/// creature, the trigger's subject; X counts the {E} just gotten and is fixed as this resolves.
fn get_energy_then_pump_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    g.change_energy(item.controller, 1);
    let x = g.state().player(item.controller).energy() as i32;
    pump(g, item.object, attacker, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_OR_EQUIPPED_CREATURE_ATTACKS,
            get_energy_then_pump_it,
            "Whenever this creature or equipped creature attacks, you get {E} (an energy counter), then it gets +X/+X until end of turn, where X is the amount of {E} you have.",
        ),
        reconfigure::attach_one_of(RECONFIGURE, "Reconfigure\u{2014}Pay {2} or {E}{E}{E}. (Pay {2} or {E}{E}{E}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach_one_of(RECONFIGURE, "Reconfigure\u{2014}Pay {2} or {E}{E}{E}. (Pay {2} or {E}{E}{E}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[reconfigure::NOT_A_CREATURE_WHILE_ATTACHED],
    reconfigure: true,
    ..oracle::RAZORFIELD_RIPPER
};
