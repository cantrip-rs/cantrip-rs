use cantrip_api::*;
use cantrip_mechanics::{library, roll_table::roll_d20_for_a_number, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Wild Magic Surge — Whenever this creature attacks, roll a d20." 1—9 exiles the top card of your library, 10—19
/// the top two, 20 the top three, and you may play those cards this turn. The exile is one library helper call, so it is one
/// change to the library.
fn wild_magic_surge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = roll_d20_for_a_number(g, item, [1, 2, 3]);
    library::exile_top_play_this_turn(g, item.controller, count as usize);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        wild_magic_surge,
        "Wild Magic Surge \u{2014} Whenever this creature attacks, roll a d20. 1\u{2014}9 | Exile the top card of your library. You may play it this turn. 10\u{2014}19 | Exile the top two cards of your library. You may play them this turn. 20 | Exile the top three cards of your library. You may play them this turn.",
    )],
    ..oracle::CHAOS_CHANNELER
};
