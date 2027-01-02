use cantrip_api::*;
use cantrip_mechanics::{choose, statics, triggers};
use cantrip_oracle as oracle;

/// "Choose an opponent" (CR 608.2d): as the ability resolves, without targeting. The choice is kept with this creature for its last
/// ability (CR 607.2d), in place of the one before it: "the last chosen player".
fn choose_an_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).collect();
    if let Some(player) = choose::player(g, item.controller, item.object, opponents, "is the last chosen player", 0)? {
        let by = g.linked(item);
        g.remember_chosen_player(by, player);
    }
    Ok(())
}

/// "Creatures attacking the last chosen player" (CR 508.5a, 506.4): whoever controls them; one attacking a planeswalker that player
/// controls or a battle they protect is not attacking the player.
fn creatures_attacking_the_last_chosen_player(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let Some(chosen) = view.state().chosen_player(view.linked_to(source)) else { return false };
    so_far.is(CardType::Creature) && view.state().attackers.iter().any(|a| a.id == affected && a.target == Target::Player(chosen))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        choose_an_opponent,
        "Targeting Relay — At the beginning of combat on your turn, choose an opponent.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        creatures_attacking_the_last_chosen_player,
        statics::have_menace,
        "Creatures attacking the last chosen player have menace.",
    )],
    ..oracle::TRIARCH_STALKER
};
