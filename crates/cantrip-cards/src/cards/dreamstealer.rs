use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT;
use cantrip_mechanics::{discard_chosen, eternalize};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player discards that many cards" (CR 510.2, 603.2, 701.9a): the
/// damaged player is the trigger's subject and the damage dealt is the number ("that many", CR 608.2h). The player chooses which
/// cards they discard, and discards all of their hand if it holds fewer than that many (CR 701.9b).
fn that_player_discards_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    discard_chosen(g, player, item.object, item.matched_damage_amount() as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            that_player_discards_that_many,
            "Whenever this creature deals combat damage to a player, that player discards that many cards.",
        )
        .damage_amount(),
        eternalize::ability(
            mana("{4}{B}{B}"),
            "Eternalize {4}{B}{B} ({4}{B}{B}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::DREAMSTEALER
};
