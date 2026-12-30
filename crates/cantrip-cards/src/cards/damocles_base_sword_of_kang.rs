use cantrip_api::*;
use cantrip_mechanics::{choose, crew::crew, sacrifice_one_of, triggers, villainous};
use cantrip_oracle as oracle;

const SACRIFICE: u8 = 0;
const LOSE_LIFE: u8 = 1;

/// "That player faces a villainous choice" (CR 701.55a): either may be chosen, one that can't be carried out too (CR 701.55b).
fn that_player_faces_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(damaged) = item.subject else { return Ok(()) };
    let options = [Label::Card(item.ability.card, SACRIFICE), Label::Card(item.ability.card, LOSE_LIFE)];
    villainous::each_faces_a_choice(g, item, &[damaged], options, |g, player, chosen| {
        if chosen == SACRIFICE {
            let nontoken: Vec<ObjectId> = choose::creatures_of(g, player).into_iter().filter(|&id| !g.obj(id).token).collect();
            return sacrifice_one_of(g, player, item.object, 1, nontoken).map(drop);
        }
        g.lose_life(player, 2);
        g.draw(item.controller, 2);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    labels: &["Sacrifice a nontoken creature of your choice", "You lose 2 life and that player draws two cards"],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            that_player_faces_the_choice,
            "Whenever Damocles Base deals combat damage to a player, that player faces a villainous choice \u{2014} They sacrifice a nontoken creature of their choice, or they lose 2 life and you draw two cards.",
        ),
        crew(3, "Crew 3"),
    ],
    ..oracle::DAMOCLES_BASE_SWORD_OF_KANG
};
