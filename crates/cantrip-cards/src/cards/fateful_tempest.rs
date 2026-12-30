use cantrip_api::*;
use cantrip_mechanics::{effects, library, vote};
use cantrip_oracle as oracle;

/// "You mill a card for each past vote, then Fateful Tempest deals damage to each opponent equal to the total mana value of
/// cards milled this way. Exile the top card of your library for each present vote. Until the end of your next turn, you may
/// play the exiled cards."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let [past, present] = vote::for_options::<2>(g, item, &CARD)?;
    let milled = g.mill_result(you, count_u32(past.len())).milled;
    let total: u32 = milled.into_iter().map(|card| g.mana_value(card)).sum();
    effects::damage_each_opponent(g, item, total);
    library::exile_top_play_until_end_of_next_turn(g, you, present.len());
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["past", "present"], ..oracle::FATEFUL_TEMPEST };
