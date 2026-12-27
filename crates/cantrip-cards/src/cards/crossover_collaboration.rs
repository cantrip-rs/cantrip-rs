use cantrip_api::*;
use cantrip_mechanics::{library, teamwork, tokens};
use cantrip_oracle as oracle;

/// "Exile the top two cards of your library. Until the end of your next turn, you may play those cards. If this spell was cast
/// using teamwork, create a Treasure token." (CR 608.2c)
fn exile_two_and_maybe_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_two_cards_play_until_end_of_next_turn(g, item)?;
    if teamwork::used(item) {
        tokens::create_treasure(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_two_and_maybe_a_treasure),
    optional_cost: Some(teamwork::optional(2)),
    labels: &["Cast without teamwork", "Teamwork 2: Tap any number of creatures you control with total power 2 or more"],
    ..oracle::CROSSOVER_COLLABORATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
