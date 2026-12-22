use cantrip_api::*;
use cantrip_mechanics::{freerunning, history, library::exile_top_play_until_end_of_next_turn};
use cantrip_oracle as oracle;

/// "Exile the top two cards of your library. If this spell's freerunning cost was paid, exile the top X cards of your library
/// instead. You may play the exiled cards until the end of your next turn." Whether the cost was paid is asked of the spell, so a
/// copy of a spell cast for freerunning exiles X too (CR 707.10). The play grant is the one Light Up the Stage uses (CR 611.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if history::cast_by_own_way(g.card_table(), g.obj(item.object), WayKind::Freerunning) {
        usize::try_from(item.x).unwrap_or(usize::MAX)
    } else {
        2
    };
    exile_top_play_until_end_of_next_turn(g, item.controller, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[freerunning::way(mana("{X}{R}"), "Freerunning {X}{R}")],
    ..oracle::MONASTERY_RAID
};
