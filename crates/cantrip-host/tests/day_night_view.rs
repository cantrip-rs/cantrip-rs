//! The game's day or night at the table (CR 732.1): every seat's view has the designation, and each time the game gains one,
//! from neither or from the other, every seat is told once.

use std::collections::HashSet;

use cantrip_engine::*;
use cantrip_host::events::{Proto, Tracker};
use cantrip_host::handles::HandleSpace;
use cantrip_host::protocol::*;
use cantrip_host::view::player_view;

static FILLER: CardDef = CardDef { name: "Day Night View Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() })
}

fn shown(g: &Game, seat: PlayerId) -> DayNightView {
    let names = vec!["You".to_string(), "Them".to_string()];
    player_view(g, seat, &mut HandleSpace::new(), &names, &[false, false], &HashSet::new(), &HashSet::new(), &HashSet::new()).day_night
}

#[test]
fn each_designation_is_in_the_view_and_told_once() {
    let mut g = game();
    let mut tracker = Tracker::new(&g);
    let mut told = |g: &Game| -> Vec<DayNight> {
        tracker.collect(g, &[], 0).into_iter().filter_map(|p| if let Proto::DayNight { now } = p { Some(now) } else { None }).collect()
    };
    assert_eq!(shown(&g, PlayerId(0)), DayNightView::Neither);
    assert!(told(&g).is_empty());
    for (now, view) in [(DayNight::Day, DayNightView::Day), (DayNight::Night, DayNightView::Night), (DayNight::Day, DayNightView::Day)] {
        g.state.update_turn(|t| t.day_night = now);
        assert_eq!([shown(&g, PlayerId(0)), shown(&g, PlayerId(1))], [view, view]);
        assert_eq!(told(&g), [now]);
        assert!(told(&g).is_empty(), "nothing new");
    }
}
