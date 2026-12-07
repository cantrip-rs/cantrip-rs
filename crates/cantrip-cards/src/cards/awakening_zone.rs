use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "CreateToken",
    "create a 0/1 colorless Eldrazi Spawn token?",
    "A 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    "Create an Eldrazi Spawn",
    "Don't",
);

/// "you may create a 0/1 colorless Eldrazi Spawn creature token." (CR 603.5, 608.2d, 701.7a): its controller chooses as the
/// ability resolves, and the token is theirs. The token's own sacrifice ability is its shared definition's.
fn may_create_an_eldrazi_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create_an_eldrazi_spawn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_create_an_eldrazi_spawn,
        "At the beginning of your upkeep, you may create a 0/1 colorless Eldrazi Spawn creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::AWAKENING_ZONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
