use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, tribute};
use cantrip_oracle as oracle;

/// "It gains haste and "When this creature dies, return it to its owner's hand."": one instruction with no duration, so both last as
/// long as it stays on the battlefield (CR 611.2a, 400.7). The ability is its own, so its controller as it dies controls it (CR
/// 603.3a).
fn gains_haste_and_the_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::Indefinite);
        g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, gains_haste_and_the_return, "When this creature enters, if tribute wasn't paid, it gains haste and \"When this creature dies, return it to its owner's hand.\"")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<2>),
    labels: tribute::LABELS,
    delayed: &[triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When this creature dies, return it to its owner's hand.")],
    ..oracle::FLAME_WREATHED_PHOENIX
};
