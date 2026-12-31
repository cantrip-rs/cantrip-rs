use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "If you control creatures named Power Plant Worker and Tower Worker" (CR 201.2a, CR 608.2h): whether this player controls a
/// creature with that name, read as the ability resolves (the name each creature has now, `library::object_names`).
fn you_control_creature_named(q: &dyn Query, player: PlayerId, name: &str) -> bool {
    q.state()
        .battlefield()
        .iter()
        .any(|&id| q.controller(id) == player && q.chars(id).is(CardType::Creature) && library::object_names(q, id).contains(&name))
}

/// "{T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower Worker, you gain 3 life instead." (CR 119.3)
fn gain_one_life_or_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let both = you_control_creature_named(g, item.controller, "Power Plant Worker")
        && you_control_creature_named(g, item.controller, "Tower Worker");
    effects::gain_life(g, item, if both { 3 } else { 1 })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, gain_one_life_or_three, "{T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower Worker, you gain 3 life instead.")],
    ..oracle::MINE_WORKER
};
