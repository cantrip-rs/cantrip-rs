use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Cast this spell only during the declare attackers step and only if you've been attacked this step." (CR 601.3, 508.6): a creature
/// was declared as an attacker attacking the caster, whether or not it is still there; one that attacks another player or a
/// planeswalker does not count, nor does one put onto the battlefield attacking (CR 508.4).
fn in_the_declare_attackers_step_you_were_attacked_in(q: &dyn Query, asker: &Asker) -> bool {
    q.state().turn.step() == Step::DeclareAttackers
        && history::this_combat(q)
            .iter()
            .any(|r| matches!(r.event, Event::Attacks { defender: Target::Player(attacked), .. } if attacked == asker.controller))
}

/// "Return target attacking creature to its owner's hand." (CR 400.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effects::return_first_target_to_hand),
    cast_only_if: Some(in_the_declare_attackers_step_you_were_attacked_in),
    ..oracle::REMOVE
};
