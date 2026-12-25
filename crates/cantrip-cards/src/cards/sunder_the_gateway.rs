use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, tokens};
use cantrip_oracle as oracle;

/// "Target nontoken artifact or enchantment an opponent controls" (CR 115.1, 111.1): only this mode prints it.
fn nontoken_artifact_or_enchantment_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.obj(id).token)
}

const NONTOKEN_ARTIFACT_OR_ENCHANTMENT_OPPONENT: TargetSpec = target(nontoken_artifact_or_enchantment_an_opponent_controls);

/// "Destroy target nontoken artifact or enchantment an opponent controls. Incubate 2." (CR 701.8a, 701.53a): you incubate whether
/// or not the permanent was destroyed (an indestructible one is not), but not when the target is illegal, as the spell then does
/// not resolve (CR 608.2b).
fn destroy_then_incubate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    tokens::incubate_n::<2>(g, item)
}

/// "Incubate 2, then transform an Incubator token you control" (CR 701.27a, 701.53a): the Incubator made here or any other you
/// control, chosen as this resolves and not a target (CR 608.2d); a lone one is taken without asking.
fn incubate_then_transform_an_incubator(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::incubate_n::<2>(g, item)?;
    let you = item.controller;
    let incubators: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| tokens::is_incubator_token(g, id)).collect();
    let chosen = if incubators.len() == 1 {
        incubators
    } else {
        choose::select(g, you, item.object, Purpose::Choose, incubators, select::cards(select::exactly(1)))?
    };
    if let Some(&incubator) = chosen.first() {
        g.transform_by(incubator, item)?;
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(destroy_then_incubate, "Destroy target nontoken artifact or enchantment an opponent controls. Incubate 2.")
        .targets(&[NONTOKEN_ARTIFACT_OR_ENCHANTMENT_OPPONENT]),
    mode(incubate_then_transform_an_incubator, "Incubate 2, then transform an Incubator token you control."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SUNDER_THE_GATEWAY };

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
