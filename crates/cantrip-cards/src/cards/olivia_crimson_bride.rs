use cantrip_api::*;
use cantrip_mechanics::hand::put_tapped_and_attacking;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const GIVEN: &str = "When you don't control a legendary Vampire, exile this creature.";

/// "When you don't control a legendary Vampire" (CR 603.8): the state trigger's "you" is the creature's controller, and
/// Vampire is read through the creature's text (CR 612.2); any legendary permanent with the creature type counts.
fn you_control_no_legendary_vampire(q: &dyn Query, asker: &Asker) -> bool {
    let vampire = q.words(asker.source).subtype(Subtype::Vampire);
    !q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.supertypes.legendary && chars.has_subtype(vampire)
    })
}

/// "Return target creature card from your graveyard to the battlefield tapped and attacking. It gains '...'" (CR 508.4,
/// 611.2a): attacking what its controller chooses, and the ability is given with no duration.
fn return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = put_tapped_and_attacking(g, card, item.controller, item.object)?;
    if g.is_on_battlefield(creature) {
        // The ability's own card: the one copied, where a copy of Olivia attacked (CR 707.2).
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        return_attacking,
        "Whenever Olivia attacks, return target creature card from your graveyard to the battlefield tapped and attacking. It gains \"When you don't control a legendary Vampire, exile this creature.\"",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[state_triggered(you_control_no_legendary_vampire, effects::exile_this, GIVEN)],
    ..oracle::OLIVIA_CRIMSON_BRIDE
};
