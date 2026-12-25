use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "A land they control", chosen on resolution (CR 608.2d), tapped or untapped, the one that just entered among them.
const LAND: Selection = Selection::of(as_many_as_can(1), &[select::LAND]).called("land");

/// Whether another land came onto the battlefield under `that` player's control together with `land`. While triggers are looked for,
/// the history stops before the whole event, so a land of theirs that it has no arrival of on any turn is one that arrived in
/// this one (as `history::itself_while_it_entered_this_turn` reads it).
fn another_land_entered_with_it(q: &dyn Query, that: PlayerId, land: ObjectId) -> bool {
    let arrived_before = |id: ObjectId| {
        let arrivals = EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Battlefield);
        q.history().select(arrivals).any(|r| matches!(r.event, Event::ZoneChange { new, .. } if new == id))
    };
    q.permanents_of(that).into_iter().any(|id| {
        id != land && q.chars(id).is(CardType::Land) && q.obj(id).controlled_since == q.state().turn.number && !arrived_before(id)
    })
}

/// "Whenever a land an opponent controls enters, if that player had another land enter the battlefield under their control this turn"
/// (CR 603.2, 603.4): the opponent the land entered under is the ability's subject. Two lands that enter together are each another
/// land to the other, so both trigger it. The "if" is asked here and not again as the ability resolves: what has happened this
/// turn stays so, and the answer can't have changed.
fn an_opponents_second_land_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Land) => {
            let that = q.controller(*new);
            let opponent = q.state().opponents(me.controller).any(|p| p == that);
            let another = || history::land_entered_under_control_this_turn(q.history(), that) || another_land_entered_with_it(q, that, *new);
            if opponent && another() { Fired::about(Target::Player(that)) } else { None }
        }
        _ => None,
    }
}

/// "They return a land they control to its owner's hand": that opponent chooses.
fn they_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, LAND)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponents_second_land_enters),
            they_return_a_land,
            "Whenever a land an opponent controls enters, if that player had another land enter the battlefield under their control this turn, they return a land they control to its owner's hand.",
        ),
    ],
    ..oracle::CONFOUNDING_CONUNDRUM
};
