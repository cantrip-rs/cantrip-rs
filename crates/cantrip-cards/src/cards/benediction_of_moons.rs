use cantrip_api::*;
use cantrip_mechanics::haunt::{self, THE_CREATURE_THIS_CARD_HAUNTS_DIES};
use cantrip_oracle as oracle;

/// A player who has left the game is no longer a player in it (CR 800.4a).
fn gain_1_life_for_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players = g.state().apnap().count() as i32;
    g.gain_life(item.controller, players);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_1_life_for_each_player),
    abilities: &[
        haunt::spell_trigger("Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)"),
        triggered(THE_CREATURE_THIS_CARD_HAUNTS_DIES, gain_1_life_for_each_player, "When the creature this card haunts dies, you gain 1 life for each player."),
    ],
    ..oracle::BENEDICTION_OF_MOONS
};
