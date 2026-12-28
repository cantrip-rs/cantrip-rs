use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Its controller creates that many 1/1 green Squirrel creature tokens." (CR 608.2h, 111.2): all the damage dealt at one time,
/// and the creature's controller as the ability resolves, or as it last was if it has left.
fn its_controller_creates_that_many_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    tokens::create(g, controller, &tokens::SQUIRREL, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALT_DAMAGE,
        its_controller_creates_that_many_squirrels,
        "Whenever enchanted creature is dealt damage, its controller creates that many 1/1 green Squirrel creature tokens.",
    )
    .damage_amount()],
    ..oracle::DRUIDS_CALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
