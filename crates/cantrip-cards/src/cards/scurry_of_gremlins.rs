use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 red Gremlin creature tokens. Then you get an amount of {E} equal to the number of creatures you control." (CR 111.1,
/// 107.14, 608.2h): counted once the Gremlins are there.
fn two_gremlins_then_energy_for_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GREMLIN, 2)?;
    g.end_sentence();
    let creatures = creatures_you_control(&*g, item.controller);
    g.change_energy(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            two_gremlins_then_energy_for_creatures,
            "When this enchantment enters, create two 1/1 red Gremlin creature tokens. Then you get an amount of {E} (energy counters) equal to the number of creatures you control.",
        ),
        ability(
            Cost::pay_energy(4),
            effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>,
            "Pay {E}{E}{E}{E}: Creatures you control get +1/+0 and gain haste until end of turn.",
        ),
    ],
    ..oracle::SCURRY_OF_GREMLINS
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREMLIN];
