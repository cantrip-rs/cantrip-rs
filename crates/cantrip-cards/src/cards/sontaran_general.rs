use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets};
use cantrip_oracle as oracle;

/// Battalion (CR 508.1): "Whenever this creature and at least two other creatures attack" - this creature is among the
/// attackers declared, and at least three creatures attack in all.
fn this_and_two_others_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. } if q.state().attackers.len() >= 3 && q.state().attackers.iter().any(|a| a.id == me.source) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "For each opponent, goad up to one target creature that player controls. Those creatures can't block this turn" (CR 701.15a, 509.1b).
fn goad_each_and_stop_blocking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    goad::goad_targets(g, item)?;
    g.end_sentence();
    effects::each_target_cant_block_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, this_and_two_others_attack),
        goad_each_and_stop_blocking,
        "Battalion \u{2014} Whenever this creature and at least two other creatures attack, for each opponent, goad up to one target creature that player controls. Those creatures can't block this turn.",
    )
    .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT])],
    ..oracle::SONTARAN_GENERAL
};
