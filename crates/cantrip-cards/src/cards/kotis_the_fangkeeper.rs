use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// "Exile the top X cards of their library, where X is the amount of damage dealt. You may cast any number of spells with mana
/// value X or less from among them without paying their mana costs." The damaged player is the trigger's subject and the damage
/// its data; `choose::exile_top_and_cast_free_within` does the rest.
fn exile_and_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(victim) = item.subject else { return Ok(()) };
    choose::exile_top_and_cast_free_within(g, item.controller, item.object, victim, item.data[0])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        exile_and_cast_free,
        "Whenever Kotis deals combat damage to a player, exile the top X cards of their library, where X is the amount of damage dealt. You may cast any number of spells with mana value X or less from among them without paying their mana costs.",
    )],
    ..oracle::KOTIS_THE_FANGKEEPER
};
