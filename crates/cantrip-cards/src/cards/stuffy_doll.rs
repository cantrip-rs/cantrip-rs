use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_DEALT_DAMAGE};
use cantrip_oracle as oracle;

/// "As this creature enters, choose a player" (CR 614.12a): any player, its own controller among them.
fn choose_a_player(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::a_player_as_enters(g, entering, "takes the damage dealt to it")
}

/// "It deals that much damage to the chosen player" (CR 120.3, 607.2d, 608.2h): the Doll is the source, as it last existed
/// if it has left, and the amount is all it was dealt, past its toughness too (ruling 2021-03-19).
fn deals_that_much_to_the_chosen_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = {
        let q: &dyn Query = g;
        q.state().chosen_player(q.text_linked(item.object))
    };
    if let Some(player) = chosen {
        g.damage(item.object, Target::Player(player), item.matched_damage_amount());
    }
    Ok(())
}

/// "This creature deals 1 damage to itself" (CR 120.3, 113.7a): it deals none if it has left, being no longer there to be
/// dealt it.
fn deals_one_damage_to_itself(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cantrip_mechanics::targets::permanent(g, item.object) {
        g.damage(item.object, Target::Object(item.object), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_player),
    abilities: &[
        triggered(
            THIS_DEALT_DAMAGE,
            deals_that_much_to_the_chosen_player,
            "Whenever this creature is dealt damage, it deals that much damage to the chosen player.",
        )
        .damage_amount(),
        ability(TAP, deals_one_damage_to_itself, "{T}: This creature deals 1 damage to itself."),
    ],
    ..oracle::STUFFY_DOLL
};
