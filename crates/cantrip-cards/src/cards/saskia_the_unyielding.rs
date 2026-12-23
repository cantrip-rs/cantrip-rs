use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "As Saskia enters, choose a player" (CR 614.12a): any player, its own controller among them.
fn choose_a_player(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::a_player_as_enters(g, entering, "is the chosen player")
}

/// "It deals that much damage to the chosen player" (CR 120.3): the creature deals the amount it dealt to the player it hit to the player
/// Saskia chose as Saskia entered, read as the ability resolves (CR 608.2h).
fn deals_that_much_to_the_chosen_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let chosen = {
        let q: &dyn Query = g;
        q.state().chosen_player(q.text_linked(item.object))
    };
    if let Some(player) = chosen {
        g.damage(creature, Target::Player(player), item.matched_damage_amount());
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_player),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
        deals_that_much_to_the_chosen_player,
        "Whenever a creature you control deals combat damage to a player, it deals that much damage to the chosen player.",
    )
    .damage_amount()],
    ..oracle::SASKIA_THE_UNYIELDING
};
