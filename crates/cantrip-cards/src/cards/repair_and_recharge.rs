use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target artifact, enchantment, or planeswalker card in your graveyard" (CR 115.1, 404.1): a card there is the types it has
/// in a graveyard, and it is in the graveyard of the caster.
fn artifact_enchantment_or_planeswalker_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact, CardType::Enchantment, CardType::Planeswalker])
        && matches!(t, Target::Object(id) if q.obj(id).zone == Zone::graveyard(asker.controller))
}

/// "Return target artifact, enchantment, or planeswalker card from your graveyard to the battlefield. Create a tapped Powerstone
/// token." (CR 608.2b, 111.10h): the card returns, and then the Powerstone is made tapped. If the target is no longer a legal
/// target the spell does nothing at all (CR 608.2b), so no Powerstone is made either.
fn return_and_make_a_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_enchantment_or_planeswalker_card_in_your_graveyard)], return_and_make_a_powerstone),
    ..oracle::REPAIR_AND_RECHARGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
