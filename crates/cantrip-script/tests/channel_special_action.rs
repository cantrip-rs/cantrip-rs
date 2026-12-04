use cantrip_engine::{EffectKind, Event, Mana, RequestKind, SpecialActionTiming, live};
use cantrip_script::{GameScript, run};

#[test]
fn the_resolved_copy_supplies_its_own_mana() {
    let script = GameScript::parse(
        include_str!(
            "../../../scenarios/channel-keeps-its-action-after-a-copy-ceases-to-exist.cantrip"
        ),
        "channel-copy-source",
    )
    .unwrap();
    let result = run(&script).unwrap();
    let game = &result.game;
    let player = game.state.seats().next().unwrap();
    let original = game.state.stack.last().unwrap().object;
    let grant = game
        .state
        .effects
        .iter()
        .find(|e| {
            matches!(
                e.kind,
                EffectKind::PlayerSpecialAction {
                    timing: SpecialActionTiming::ManaAbility,
                    ..
                }
            )
        })
        .unwrap();

    assert_ne!(grant.source, original);
    assert!(
        !live(&game.state, grant.source),
        "the spell copy has ceased to exist"
    );
    let mana = game
        .state
        .mana_from_of(player)
        .find(|m| m.pool.get(Mana::C) > 0)
        .unwrap();
    assert_eq!(mana.source, grant.source);
    assert!(!game.log.iter().any(
        |r| matches!(r.event, Event::AbilityActivated { source, .. } if source == grant.source)
    ));
    // At priority the action is offered once, by the mana-ability window, never again as a priority-timed action.
    let Some(RequestKind::Priority { options }) = game.pending().map(|r| &r.kind) else {
        panic!("the game hands over at Bot1's priority")
    };
    assert_eq!(
        options.iter().filter(|o| o.source == Some(grant.source)).count(),
        1
    );
}
