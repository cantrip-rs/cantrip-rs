use cantrip_engine::*;
use cantrip_script::{GameScript, run};

const SCENE: &str = include_str!(
    "../../../scenarios/storied-veteran-graveyard-permission-stops-when-abilities-are-lost.cantrip"
);

#[test]
fn the_own_graveyard_permission_ends_when_the_card_loses_its_abilities() {
    let script = GameScript::parse(SCENE, "storied-veteran-permission-loss").unwrap();
    let result = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report));
    let game = &result.game;
    let veteran = game
        .state
        .zone(Zone::graveyard(PlayerId(0)))
        .iter()
        .copied()
        .find(|&id| game.name(id) == "Storied Veteran")
        .expect("Veteran remains in its owner's graveyard");
    assert!(game.lost_all_abilities(veteran));
}

#[test]
fn another_permission_still_casts_the_card_after_its_own_ability_is_lost() {
    let script_text = include_str!("../../../scenarios/storied-veteran-external-permission-still-works-after-ability-loss.cantrip");
    let script = GameScript::parse(script_text, "storied-veteran-external-permission-after-ability-loss").unwrap();
    let result = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report));
    let game = &result.game;
    let veteran = game
        .state
        .zone(Zone::new(ZoneKind::Battlefield, PlayerId(0)))
        .iter()
        .copied()
        .find(|&id| game.name(id) == "Storied Veteran")
        .expect("the separate graveyard permission cast the Veteran");
    assert_eq!(game.state.obj(veteran).counters(CounterKind::Finality), 0);
}

/// The scene without Yixlid Jailer. The Jailer in play and the Jailer left in hand differ by its mana and by the choice
/// Innocent Blood then has, so the lines that show either are left out.
#[test]
fn the_intrinsic_permission_is_offered_without_ability_loss_and_its_spell_enters_with_finality() {
    let scene = SCENE.replace("\r\n", "\n");
    let (play, _) = scene.split_once("[Expect]\n").expect("the scene has expectations");
    let cast = "Bot1.Hand.Yixlid Jailer.Cast\nBot1.Pass\nBot2.Pass\n";
    assert!(play.contains(cast), "the scene casts the Jailer");
    let play = play.replace(cast, "");
    let (mut text, mut refused) = (String::new(), false);
    for line in play.lines() {
        match line {
            "Bot1.Choose(Storied Veteran)" => continue,
            mana if mana.starts_with("? Bot1.Mana") => continue,
            "! Bot1.Graveyard.Storied Veteran.Cast" => {
                refused = true;
                text += "Bot1.Graveyard.Storied Veteran.Cast\nBot1.Pass\nBot2.Pass";
            }
            other => text += other,
        }
        text.push('\n');
    }
    assert!(refused, "the scene refuses the graveyard cast");
    text += "[Expect]\nBot1.Hand = Swamp; Swamp; Yixlid Jailer\nBot1.Battlefield.Storied Veteran.Counters.Finality = 1\nExile.Count = 0\n";
    let script = GameScript::parse(&text, "storied-veteran-permission-positive-control").unwrap();
    let result = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report));
    let game = &result.game;
    let veteran = game
        .state
        .zone(Zone::new(ZoneKind::Battlefield, PlayerId(0)))
        .iter()
        .copied()
        .find(|&id| game.name(id) == "Storied Veteran")
        .expect("the graveyard permission cast the Veteran");
    assert_eq!(game.state.obj(veteran).counters(CounterKind::Finality), 1);
}
