//! Master of Ceremonies asks each opponent for money, friends or secrets, and for nothing else.
use cantrip_engine::{label_text_in, RequestKind};
use cantrip_script::{run, GameScript};

#[test]
fn an_opponent_is_offered_exactly_three_choices() {
    let source = include_str!("../../../scenarios/master-of-ceremonies-you-share-what-each-opponent-chooses.cantrip")
        .split("Bot2.Modes(Money)").next().unwrap().to_owned()
        + "[Handover Bot2.Modes]\n";
    let script = GameScript::parse(&source, "master of ceremonies prompt").unwrap();
    let game = run(&script).map_err(|failure| failure.report).unwrap().game;
    let RequestKind::ChooseModes { modes, eligible, count, .. } = &game.pending().expect("the opponent's choice").kind else {
        panic!("expected the choice of a word")
    };
    assert_eq!(*count, 1);
    assert_eq!(eligible, &[0, 1, 2]);
    assert_eq!(modes.iter().map(|m| label_text_in(game.cards, m)).collect::<Vec<_>>(), ["Money", "Friends", "Secrets"]);
}
