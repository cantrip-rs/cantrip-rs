use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever O-Kagachi deals combat damage to a player, if that player attacked you during their last turn" (CR 510.2, 603.4,
/// 508.1b): the player dealt the damage is the trigger's subject, so the "if" is asked of the event here and again as the ability
/// resolves.
fn hits_a_player_who_attacked_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::deals_combat_damage_to_player_event(q, me.source, event)?;
    fired.subject.player().is_some_and(|player| history::attacked_you_during_their_last_turn(q, player, me.controller)).then_some(fired)
}

/// "Exile target nonland permanent that player controls" (CR 406.1), the "if" checked again (CR 603.4).
fn exile_it_if_that_player_attacked_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match item.subject.player() {
        Some(player) if history::attacked_you_during_their_last_turn(g, player, item.controller) => effects::exile_first_target(g, item),
        _ => Ok(()),
    }
}

/// "Target nonland permanent that player controls" (CR 115.1, 603.3d).
fn nonland_permanent_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLAND_PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, hits_a_player_who_attacked_you),
        exile_it_if_that_player_attacked_you,
        "Whenever O-Kagachi deals combat damage to a player, if that player attacked you during their last turn, exile target nonland permanent that player controls.",
    )
    .targets(&[target(nonland_permanent_that_player_controls)])],
    ..oracle::O_KAGACHI_VENGEFUL_KAMI
};
