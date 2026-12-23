use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "It entered from your library or was cast from your library" (CR 400.7, 601.2a): a library is its owner's (CR 400.3), so only
/// Fblthp's owner has it come from theirs, whoever put it onto the battlefield or cast it.
fn came_from_your_library(q: &dyn Query, item: &StackItem) -> bool {
    let entered_from_library = || {
        q.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Battlefield)).any(
            |r| matches!(r.event, Event::ZoneChange { new, from, .. } if new == item.object && from.is(ZoneKind::Library)),
        )
    };
    let cast_from_library = || history::cast_of(q, item.object).is_some_and(|cast| cast.from == ZoneKind::Library);
    q.obj(item.object).owner == item.controller && (entered_from_library() || cast_from_library())
}

/// "Draw a card. If [it came from your library], draw two cards instead" (CR 121.1, 608.2c).
fn draw_one_or_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = if came_from_your_library(g, item) { 2 } else { 1 };
    effects::draw(g, item, cards)
}

/// "Shuffle Fblthp into its owner's library" (CR 701.24c): the library is shuffled even if Fblthp has left the battlefield.
fn shuffle_into_its_owners_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            draw_one_or_two,
            "When Fblthp enters, draw a card. If it entered from your library or was cast from your library, draw two cards instead.",
        ),
        triggered(
            when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell),
            shuffle_into_its_owners_library,
            "When Fblthp becomes the target of a spell, shuffle Fblthp into its owner's library.",
        ),
    ],
    ..oracle::FBLTHP_THE_LOST
};
