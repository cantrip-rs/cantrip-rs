use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target Aura and/or Equipment cards from your graveyard" (CR 115.1, 205.3).
fn aura_or_equipment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Aura, Subtype::Equipment])
}

/// "Return target creature card from your graveyard to the battlefield, then return up to two target Aura and/or Equipment cards from
/// your graveyard to the battlefield attached to that creature." (CR 608.2c, 303.4i, 301.5e): the ones still legal enter together
/// attached to it. An Aura that can't enchant it, or with no creature returned, stays; such an Equipment enters unattached.
fn return_creature_then_attachments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let returned = match targets::object(g, item, 0) {
        Some(card) => Some(g.put_onto_battlefield(card, you, false)?).filter(|&creature| g.is_on_battlefield(creature)),
        None => None,
    };
    g.end_sentence();
    let cards: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| targets::object(g, item, slot)).collect();
    if let Some(creature) = returned {
        let attached: Vec<(ObjectId, PlayerId, ObjectId)> = cards.into_iter().map(|card| (card, you, creature)).collect();
        g.put_all_onto_battlefield_attached(&attached)?;
    } else {
        // "That creature" is undefined, a creature card still in the graveyard included, which Animate Dead could enchant.
        let unattached: Vec<(ObjectId, PlayerId)> =
            cards.into_iter().filter(|&card| !g.chars(card).has_subtype(Subtype::Aura)).map(|card| (card, you)).collect();
        g.put_all_onto_battlefield(&unattached)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::CREATURE_CARD_IN_YOUR_GRAVEYARD,
            TargetSpec { min: 0, max: 2, ..target(aura_or_equipment_card_in_your_graveyard) }.labelled("Aura and Equipment cards"),
        ],
        return_creature_then_attachments,
    ),
    ..oracle::UNFINISHED_BUSINESS
};
