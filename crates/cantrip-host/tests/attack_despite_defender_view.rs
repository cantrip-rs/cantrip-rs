//! What a creature with defender's face says of a permission to attack as though it didn't have defender (CR 702.3b, 609.4):
//! unconditionally where it may attack everything its controller could attack, naming the players, planeswalkers and battles
//! where it may attack only some of them (Weathered Sentinels' "players who attacked you during their last turn"), and nothing
//! where it may attack none.
use std::collections::HashSet;

use cantrip_api::*;
use cantrip_engine::{Game, Setup};
use cantrip_host::{handles::HandleSpace, view::player_view};

static WALL: CardDef = CardDef {
    name: "Wall that may attack nobody",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(5),
    keywords: Keywords::of(&[Keyword::Defender]),
    attacks_despite_defender: &[|_, _, _, _| false],
    ..CardDef::BLANK
};
static WALL_ONE: CardDef = CardDef {
    name: "Wall that may attack the second seat",
    attacks_despite_defender: &[|_, asker, creature, at| creature == asker.source && at == Target::Player(PlayerId(1))],
    ..WALL
};
static WALL_ALL: CardDef =
    CardDef { name: "Wall that may attack anything", attacks_despite_defender: &[|_, asker, creature, _| creature == asker.source], ..WALL };

const TEXT: &str = "as though it didn't have defender";

#[test]
fn a_permission_for_some_defenders_names_them_and_one_for_all_says_it_plainly() {
    let cards = Box::leak(Box::new(CardTable::new([&WALL, &WALL_ONE, &WALL_ALL])));
    let mut game = Game::new(cards, &Setup { decks: vec![vec![], vec![], vec![]], ..Default::default() });
    let you = PlayerId(0);
    let mut put = |def| {
        let id = game.state.push_obj(Obj::new(cards.id_of(def), you, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let none = put(&WALL);
    let one = put(&WALL_ONE);
    let all = put(&WALL_ALL);
    let empty = HashSet::new();
    let names = ["Ann".to_string(), "Bob".to_string(), "Cy".to_string()];
    for (viewer, whom) in [(PlayerId(0), "Bob"), (PlayerId(1), "you"), (PlayerId(2), "Bob")] {
        let mut handles = HandleSpace::new();
        let view = player_view(&game, viewer, &mut handles, &names, &[false, false, false], &empty, &empty, &empty);
        let (none, one, all) = (handles.handle(none), handles.handle(one), handles.handle(all));
        let lines = |handle| -> Vec<String> {
            let object = view.objects.iter().find(|o| o.handle == handle).unwrap();
            object.granted_abilities.iter().map(|a| a.text.clone()).filter(|t| t.contains(TEXT)).collect()
        };
        assert_eq!(lines(one), vec![format!("Can attack {whom} {TEXT}.")], "viewer {viewer:?}");
        assert_eq!(lines(all), vec![format!("Can attack {TEXT}.")], "viewer {viewer:?}");
        assert!(lines(none).is_empty(), "viewer {viewer:?}");
    }
}
