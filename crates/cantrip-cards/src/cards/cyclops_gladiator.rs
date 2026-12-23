use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS_SUBJECT;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

const THIS_MAY_DEAL_DAMAGE: Question = Question::new("DealDamage", "have {source} deal damage to that creature?", "Chosen as the ability resolves", "Deal damage", "Don't");

/// "Whenever this creature attacks, you may have it deal damage equal to its power to target creature defending player controls. If
/// you do, that creature deals damage equal to its power to this creature." One choice, made on resolution (CR 608.2d); with the
/// target no longer legal there is nothing to choose (CR 608.2b). A Gladiator that has left the battlefield still deals the power it
/// last had (the ruling of 2010-08-15).
fn may_bite_then_be_bitten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_some() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&THIS_MAY_DEAL_DAMAGE))? {
        fight::this_and_first_target_bite_each_other(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS_SUBJECT, may_bite_then_be_bitten, "Whenever this creature attacks, you may have it deal damage equal to its power to target creature defending player controls. If you do, that creature deals damage equal to its power to this creature.")
            .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::CYCLOPS_GLADIATOR
};
