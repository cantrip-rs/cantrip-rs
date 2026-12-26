use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_oracle as oracle;

/// "A land they control", chosen on resolution (CR 608.2d), tapped or untapped: with no land nothing is returned.
const LAND: Selection = Selection::of(as_many_as_can(1), &[select::LAND]).called("land");

/// "Whenever a player puts a nontoken creature onto the battlefield" (CR 603.2, 603.6a): the player who put it there (CR 110.2a,
/// `Event::ZoneChange::put_by`), who is the event's subject, whoever controls the creature or owns it. A creature spell is put
/// there by its controller as it resolves (CR 608.3a).
fn a_player_puts_a_nontoken_creature(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, put_by: Some(player), .. }
            if to.is(ZoneKind::Battlefield) && !q.obj(*new).token && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "That player returns a land they control to its owner's hand": the player who put the creature there chooses.
fn that_player_returns_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, LAND)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_player_puts_a_nontoken_creature),
        that_player_returns_a_land,
        "Whenever a player puts a nontoken creature onto the battlefield, that player returns a land they control to its owner's hand.",
    )],
    ..oracle::OVERBURDEN
};
