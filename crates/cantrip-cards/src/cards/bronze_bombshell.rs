use cantrip_api::*;
use cantrip_oracle as oracle;

/// "A player other than this creature's owner controls it" (CR 603.8, 108.3).
fn another_player_controls_it(q: &dyn Query, asker: &Asker) -> bool {
    asker.controller != q.obj(asker.source).owner
}

/// "That player sacrifices it. If the player does, this creature deals 7 damage to the player." (CR 701.21a, 608.2h): "that player" is
/// the one who controlled it as this triggered, who controls the ability. If it has left the battlefield or changed controllers since,
/// they can't sacrifice it and are dealt nothing (the ruling).
fn sacrificed_for_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.sacrifice(item.controller, &[item.object]).is_empty() {
        g.damage(item.object, Target::Player(item.controller), 7);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        another_player_controls_it,
        sacrificed_for_seven,
        "When a player other than this creature's owner controls it, that player sacrifices it. If the player does, this creature deals 7 damage to the player.",
    )],
    ..oracle::BRONZE_BOMBSHELL
};
