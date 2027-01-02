use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Forest Dryad land creature token for each time you've cast your commander from the command zone this
/// game." (CR 903.8, 111.1): counted as the ability resolves, a countered cast included (the ruling), all of your commanders
/// together.
fn a_forest_dryad_for_each_commander_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = commander::times_cast_from_the_command_zone(&*g, item.controller);
    tokens::create(g, item.controller, &tokens::FOREST_DRYAD, times)?;
    Ok(())
}

/// "Land creatures you control get +X/+X until end of turn, where X is Jyoti's power." (CR 608.2h, 611.2c, 107.1b): X and the set
/// of creatures are determined once as this resolves (the ruling), Jyoti's last known power if she has left; a negative power
/// is 0.
fn land_creatures_get_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.controller(id) == you && g.chars(id).is(CardType::Land), x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_forest_dryad_for_each_commander_cast,
            "When Jyoti enters, create a 1/1 green Forest Dryad land creature token for each time you've cast your commander from the command zone this game.",
        ),
        triggered(
            triggers::EACH_BEGINNING_OF_COMBAT,
            land_creatures_get_x,
            "At the beginning of each combat, land creatures you control get +X/+X until end of turn, where X is Jyoti's power.",
        ),
    ],
    ..oracle::JYOTI_MOAG_ANCIENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOREST_DRYAD];
