use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "If it's a creature, it gets +2/+2 until end of turn": asked again of that permanent as the ability resolves (CR 603.4).
fn it_gets_two_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if matches!(item.subject, Target::Object(permanent) if g.chars(permanent).is(CardType::Creature)) { triggers::subject_gets::<2, 2>(g, item) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ENTERED_FACE_DOWN, triggers::face_down_creature_you_control_enters),
            |g, item| lands::may_search_basic_land_to_hand(g, item.controller, item.object),
            "Whenever a face-down creature you control enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        ),
        triggered(
            when_asked(EventMask::TURNED_FACE_UP, triggers::creature_you_control_turned_face_up),
            it_gets_two_two,
            "Whenever a permanent you control is turned face up, if it's a creature, it gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::TRAIL_OF_MYSTERY
};
