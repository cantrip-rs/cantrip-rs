use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::plus_pt, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return this card from your graveyard to the battlefield." (CR 400.7f): the card this Aura
/// became, only if it is in the graveyard of the ability's controller - a card goes to its owner's, so one who controlled an
/// Aura they don't own returns nothing (the ruling, 2004-12-01). It enters without being cast, so its controller chooses what
/// it enchants, and with nothing to enchant it stays there (CR 303.4f, 303.4g; the ruling, 2005-08-01).
fn return_this_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId, bool)> = g
        .found_aura_after_enchanted_left(item.object, creature)
        .into_iter()
        .filter(|&card| g.obj(card).owner == item.controller && g.obj(card).zone.is(ZoneKind::Graveyard))
        .map(|card| (card, item.controller, false))
        .collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield_with_counters(&cards, &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_this_card,
        "When enchanted creature dies, return this card from your graveyard to the battlefield.",
    )],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<-1, -1>, "Enchanted creature gets -1/-1.")],
    ..oracle::SCREAMS_FROM_WITHIN
};
