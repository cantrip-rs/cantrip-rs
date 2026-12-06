use cantrip_engine::{first_choices, PlayerId, Purpose, RequestKind};
use cantrip_script::{Advance, GameScript, Scripted};

/// The choice's caption, as the prompt shows it: its kind, printed "basic Forest", read through the words the core captured
/// of the text asking (`Request::words`, CR 612.1) with the Oracle text's renderer.
fn choice(script: &str, expected_kind: &str, expected_card: &str) {
    let script = GameScript::parse(script, "Gaea's Touch choice").unwrap();
    let mut table = Scripted::deal(script).unwrap();
    let mut found = false;
    loop {
        match table.advance(&[PlayerId(0), PlayerId(1)]).unwrap() {
            Advance::Ask(expected) => {
                if let RequestKind::ChooseCards { purpose: Purpose::PutOntoBattlefield, rule, source, .. } = &expected.request.kind {
                    assert_eq!(rule.kind, "basic Forest", "worded as printed");
                    let game = table.game();
                    let card = game.cards.get(game.chars(*source).card);
                    assert_eq!(cantrip_engine::text::changed_text(rule.kind, card, game.cards, expected.request.words()), expected_kind);
                    let cards = first_choices(game, &expected.request);
                    assert!(cards.iter().any(|&c| game.name(c) == expected_card));
                    found = true;
                }
                table.answered(expected.intent).unwrap();
            }
            Advance::Check(_) => panic!("unexpected client check"),
            Advance::Done => break,
        }
    }
    assert!(found, "choice was asked");
    table.verdict().unwrap();
}

#[test]
fn choice_caption_follows_land_type_text() {
    choice(include_str!("../../../scenarios/gaeas-touch-puts-basic-forest-once-per-turn.cantrip"), "basic Forest", "Forest");
    let changed = include_str!("../../../scenarios/gaeas-touch-text-change-island.cantrip");
    for (land, kind) in [("Island", "basic Island"), ("Plains", "basic Plains"), ("Swamp", "basic Swamp"), ("Mountain", "basic Mountain")] {
        choice(&changed.replace("Island", land), kind, land);
    }
}
