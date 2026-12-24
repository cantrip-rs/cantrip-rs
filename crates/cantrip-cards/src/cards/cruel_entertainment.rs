use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Another target player" (CR 115.1, 115.3): any player but the one already chosen as the spell's first target.
fn another_player_filter(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(_)) && !q.chosen_targets().contains(&t)
}

const ANOTHER_PLAYER: TargetSpec = target(another_player_filter);

/// "Choose target player and another target player. The first player controls the second player during the second
/// player's next turn, and the second player controls the first player during the first player's next turn." (CR 724.1): the
/// player who gains the control is not the spell's controller, whom `control_next` would give it to, so both effects are
/// added here. With one of the two no longer a legal target neither can control the other (CR 608.2b).
fn control_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(first), Some(second)) = (targets::player(g, item, 0), targets::player(g, item, 1)) else {
        return Ok(());
    };
    let turn = ControlWindow::Turn { then_extra_turn: false };
    g.one_instruction(&mut |g: &mut dyn Game| {
        g.add_player_effect(first, item.object, EffectKind::ControlNext { player: second, window: turn }, Duration::Indefinite);
        g.add_player_effect(second, item.object, EffectKind::ControlNext { player: first, window: turn }, Duration::Indefinite);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, ANOTHER_PLAYER], control_each_other),
    ..oracle::CRUEL_ENTERTAINMENT
};
