use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, rampage, regenerate};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, defending player discards a card at random."
fn defending_player_discards_a_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    discard_at_random(g, player, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            defending_player_discards_a_card_at_random,
            "Whenever this creature becomes blocked, defending player discards a card at random.",
        ),
    ],
    ..oracle::CORRUPT_OFFICIAL
};
