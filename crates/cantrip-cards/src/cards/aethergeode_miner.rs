use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return, triggers};
use cantrip_oracle as oracle;

/// "Pay {E}{E}: Exile this creature, then return it to the battlefield under its owner's control" (CR 701.13, 400.7): what returns is a
/// new object, so it is summoning sick if it comes back this turn (CR 302.6).
fn blink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return(g, &[item.object])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::you_get_energy::<2>,
            "Whenever this creature attacks, you get {E}{E} (two energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            blink,
            "Pay {E}{E}: Exile this creature, then return it to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::AETHERGEODE_MINER
};
