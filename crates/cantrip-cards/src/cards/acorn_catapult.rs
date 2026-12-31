use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, tokens};
use cantrip_oracle as oracle;

/// "This artifact deals 1 damage to any target. That permanent's controller or that player creates a 1/1 green Squirrel creature
/// token." The recipient is read as the ability resolves: the controller of a permanent target, or the player targeted (CR 608.2b).
/// The token is created under that recipient, not under the ability's controller.
fn damage_and_create_squirrel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    let recipient = match g.state().target(item, 0) {
        Target::Player(player) => player,
        Target::Object(id) => g.controller(id),
        _ => return Ok(()),
    };
    damage_target(g, item, 0, 1);
    g.end_sentence();
    tokens::create(g, recipient, &tokens::SQUIRREL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), damage_and_create_squirrel, "{1}, {T}: This artifact deals 1 damage to any target. That permanent's controller or that player creates a 1/1 green Squirrel creature token.").targets(&[targets::ANY])],
    ..oracle::ACORN_CATAPULT
};
