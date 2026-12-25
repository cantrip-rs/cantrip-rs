use cantrip_api::*;
use cantrip_mechanics::{targets, your_upkeep};
use cantrip_oracle as oracle;

fn aura_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Aura])
}

/// "Activate only during your upkeep and only if Hakim isn't enchanted" (CR 602.5): asked as the ability is activated, not as
/// it resolves, so two activations in one upkeep can each return an Aura.
fn your_upkeep_and_not_enchanted(q: &dyn Query, asker: &Asker) -> bool {
    your_upkeep(q, asker) && !targets::is_enchanted(q, asker.source)
}

/// "Return target Aura card from your graveyard to the battlefield attached to Hakim" (CR 303.4i): an Aura that can't enchant
/// this creature, or that finds it gone, stays in the graveyard. Nothing happens if the card is no longer a legal target (CR 608.2b).
fn return_aura_attached_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(aura) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_attached(aura, item.controller, item.object)?;
    Ok(())
}

/// "Destroy all Auras attached to Hakim" (CR 701.8a): whoever controls them, all at once.
fn destroy_all_auras_attached_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let auras: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.obj(id).attached_to == Some(item.object) && g.chars(id).has_subtype(aura))
        .collect();
    g.destroy_all(&auras);
    Ok(())
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}{U}"),
            return_aura_attached_to_this,
            "{U}{U}: Return target Aura card from your graveyard to the battlefield attached to Hakim. Activate only during your upkeep and only if Hakim isn't enchanted.",
        )
        .targets(&[target(aura_card_in_your_graveyard)])
        .condition(your_upkeep_and_not_enchanted),
        ability(cost("{U}{U}").and(TAP), destroy_all_auras_attached_to_this, "{U}{U}, {T}: Destroy all Auras attached to Hakim."),
    ],
    ..oracle::HAKIM_LOREWEAVER
};
