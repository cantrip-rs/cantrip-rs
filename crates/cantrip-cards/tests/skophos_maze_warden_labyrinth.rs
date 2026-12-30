//! Skophos Maze-Warden's trigger, asked as the engine asks it (`TriggeredDef::asked`): the engine has no card named Labyrinth of
//! Skophos to target a creature with, so a land of that name stands in for it here.
use cantrip_api::*;
use cantrip_engine::{Game, Setup};

static LABYRINTH: CardDef = CardDef { name: "Labyrinth of Skophos", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

#[test]
fn it_triggers_on_another_creature_targeted_by_an_ability_of_your_labyrinth_alone() {
    let mut cards = cantrip_cards::all();
    cards.push(&LABYRINTH);
    let table = Box::leak(Box::new(CardTable::new(cards)));
    let mut game = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    let (you, opponent) = (PlayerId(0), PlayerId(1));
    let mut put = |name: &str, player: PlayerId| {
        let id = game.state.push_obj(Obj::new(table.find(name).unwrap(), player, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let warden = put("Skophos Maze-Warden", you);
    let (yours, theirs, mox) = (put("Memnite", you), put("Memnite", opponent), put("Mox Ruby", you));
    let (labyrinth, forest, their_labyrinth) = (put(LABYRINTH.name, you), put("Forest", you), put(LABYRINTH.name, opponent));

    let card = table.find("Skophos Maze-Warden").unwrap();
    let (index, asked) = table.get(card).abilities.iter().enumerate()
        .find_map(|(i, a)| if let AbilityDef::Triggered(t) = a { Some((i as u8, t.asked.unwrap())) } else { None }).unwrap();
    let asker = Asker::ability(warden, you, AbilityInstance::new(AbilityRef { card, index }, Acquired::OWN), None);
    let triggers = |target: ObjectId, by: ObjectId, controller: PlayerId, ability: bool| {
        let (types, whose) = (game.chars(target).types, Some(game.controller(target)));
        asked(&game, &asker, &Event::BecameTarget { target: Target::Object(target), by, controller, ability, serial: 1, types, whose, chosen: true }).map(|fired| fired.subject)
    };
    assert_eq!(triggers(yours, labyrinth, you, true), Some(Target::Object(yours)));
    assert_eq!(triggers(theirs, labyrinth, you, true), Some(Target::Object(theirs)), "whoever controls the creature");
    assert_eq!(triggers(warden, labyrinth, you, true), None, "another creature");
    assert_eq!(triggers(mox, labyrinth, you, true), None, "a creature");
    assert_eq!(triggers(yours, forest, you, true), None, "a land of another name");
    assert_eq!(triggers(yours, their_labyrinth, opponent, true), None, "a land you control");
    assert_eq!(triggers(yours, labyrinth, you, false), None, "an ability, not a spell");
}
