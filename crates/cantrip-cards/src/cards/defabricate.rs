use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or enchantment spell" (CR 115.1, 112.1): a spell on the stack with either card type.
fn artifact_or_enchantment_spell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id)
            && (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Enchantment)))
}

/// "Counter target activated or triggered ability." (CR 701.6, 113.3b-c): a delayed triggered ability too (the ruling).
fn counter_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

/// "Choose one —" (CR 700.2).
static MODAL: ModalDef = modes(&[
    // "Counter target artifact or enchantment spell. If that spell is countered this way, exile it instead of putting it
    // into its owner's graveyard." (CR 701.6a, 614.1a)
    mode(effects::counter_first_target_into_exile, "Counter target artifact or enchantment spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.")
        .targets(&[target(artifact_or_enchantment_spell)]),
    mode(counter_ability, "Counter target activated or triggered ability.")
        .targets(&[targets::ACTIVATED_OR_TRIGGERED_ABILITY]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DEFABRICATE };
