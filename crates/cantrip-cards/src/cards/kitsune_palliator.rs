use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "Prevent the next 1 damage that would be dealt to each creature and each player this turn": one shield of 1 for every creature
/// on the battlefield and every player, each its own shield (CR 615.11), made as one instruction (CR 608.2c).
fn prevent_next_1_to_each_creature_and_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        let creatures = effects::creatures_on_the_battlefield(g);
        let players: Vec<_> = g.state().apnap().collect();
        for id in creatures {
            prevention::this_turn(g, item, Target::Object(id), 0, Shield::Next(1));
        }
        for p in players {
            prevention::this_turn(g, item, Target::Player(p), 0, Shield::Next(1));
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        prevent_next_1_to_each_creature_and_player,
        "{T}: Prevent the next 1 damage that would be dealt to each creature and each player this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent the next 1 damage that would be dealt to each creature and each player this turn.")],
    ..oracle::KITSUNE_PALLIATOR
};
