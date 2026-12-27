use cantrip_api::*;
use cantrip_mechanics::{adapt, devoid, effects, tokens, triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS};
use cantrip_oracle as oracle;

const MAY_CREATE: Question = Question::new("CreateToken", "create a 0/1 colorless Eldrazi Spawn creature token?", "", "Create it", "Don't");

/// "You may create a 0/1 colorless Eldrazi Spawn creature token" (CR 608.2d, 111.1): chosen as the ability resolves.
fn may_create_a_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CREATE))? {
        tokens::create_an_eldrazi_spawn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ability(cost("{1}{G}"), adapt::adapt_this::<1>, "{1}{G}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)"),
        triggered(
            PLUS_ONE_COUNTERS_PUT_ON_THIS,
            may_create_a_spawn,
            "Whenever one or more +1/+1 counters are put on this creature, you may create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
        ),
    ],
    ..oracle::BASKING_BROODSCALE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
