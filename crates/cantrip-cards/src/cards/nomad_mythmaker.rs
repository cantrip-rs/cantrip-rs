use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target Aura card from a graveyard" (CR 115.1, 303.4): an Aura card in any player's graveyard, the Aura word read through the
/// asker's source (CR 612).
fn aura_card_in_a_graveyard_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Enchantment])
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Aura)))
}

const AURA_CARD_IN_A_GRAVEYARD: TargetSpec = target(aura_card_in_a_graveyard_filter);

/// "Put target Aura card from a graveyard onto the battlefield under your control attached to a creature you control" (CR 303.4f,
/// 303.4i): the creature is not a target; you choose it as the ability resolves, among the creatures you control that the Aura could
/// enchant. With none, the Aura stays in its graveyard. Nothing happens if the Aura is no longer a legal target (CR 608.2b).
fn put_aura_attached_to_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(aura) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let hosts: Vec<ObjectId> = creatures.into_iter().filter(|&host| g.could_enter_attached(aura, you, host)).collect();
    if let Some(&host) = choose::select(g, you, aura, Purpose::Choose, hosts, select::creature_permanents(select::exactly(1)))?.first() {
        g.put_onto_battlefield_attached(aura, you, host)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        put_aura_attached_to_creature,
        "{W}, {T}: Put target Aura card from a graveyard onto the battlefield under your control attached to a creature you control.",
    )
    .targets(&[AURA_CARD_IN_A_GRAVEYARD])],
    ..oracle::NOMAD_MYTHMAKER
};
