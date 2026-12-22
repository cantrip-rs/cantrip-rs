use cantrip_api::*;
use cantrip_mechanics::{spectacle, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to you and you draw a card." (CR 603.6a, 120.3, 121.1): one instruction, so
/// the damage and the draw are not split (the damage uses the creature's last known information if it has left, CR 608.2h).
fn damage_you_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.damage(item.object, Target::Player(item.controller), 1);
        g.draw(item.controller, 1);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        damage_you_and_draw,
        "When this creature enters, it deals 1 damage to you and you draw a card.",
    )],
    ways: &[spectacle::way(mana("{2}{B}"), "Spectacle {2}{B}")],
    ..oracle::BLADE_JUGGLER
};
