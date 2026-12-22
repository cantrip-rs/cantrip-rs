use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static SHUFFLE: Question = Question::new("ShuffleGuanYu", "shuffle Guan Yu into your library?", "", "Shuffle it in", "Leave it");

/// "When Guan Yu is put into your graveyard from the battlefield" (CR 603.10a, 400.3): not "dies", so it doesn't trigger for a player who
/// controls Guan Yu without owning it.
fn guan_yu_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_into_your_graveyard(q, me, event, |_, old| old == me.source)?;
    Fired::PLAIN
}

/// "You may shuffle Guan Yu into your library" (CR 608.2d, 701.24c): the trigger's object is the permanent, so the card it became is
/// looked for in the graveyard (CR 400.7e) and its controller is asked only while it is still there.
fn may_shuffle_it_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.object);
    if cards.is_empty() {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SHUFFLE))? {
        g.put_into_library(&cards, LibraryPlace::ShuffledIn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, guan_yu_is_put_into_your_graveyard),
        may_shuffle_it_in,
        "When Guan Yu is put into your graveyard from the battlefield, you may shuffle Guan Yu into your library.",
    )],
    ..oracle::GUAN_YU_SAINTED_WARRIOR
};
