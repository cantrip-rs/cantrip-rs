use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for an Equipment or Vehicle card, put that card onto the battlefield, then shuffle. If it has mana value
/// less than the sacrificed permanent's mana value, scry 2." (CR 701.23, 202.3, 608.2h): the card's mana value is read once it is
/// on the battlefield, where it may be a copy of something else (CR 707.2) - in the library if it could not enter - and compared
/// with the sacrificed permanent's as it last was on the battlefield; one equal to it isn't less. With nothing found there is
/// nothing to compare.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    let rule = select::cards(select::up_to(1))
        .with(select::subtype_card_of_either::<{ lands::sub(Subtype::Equipment) }, { lands::sub(Subtype::Vehicle) }>())
        .called("Equipment or Vehicle card");
    let found = library::search(g, you, you, item.object, SearchDestination::Battlefield, rule)?;
    let entering: Vec<(ObjectId, PlayerId)> = found.iter().map(|&card| (card, you)).collect();
    let entered = if entering.is_empty() { Vec::new() } else { g.put_all_onto_battlefield(&entering)? };
    g.end_sentence();
    g.shuffle(you);
    g.end_sentence();
    if let (Some(&it), Some(old)) = (entered.first().or(found.first()), sacrificed)
        && g.mana_value(it) < g.mana_value(old)
    {
        effects::scry(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // As an additional cost to cast this spell, sacrifice an artifact or creature.
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact_or_creature)),
    spell: spell(&[], resolve),
    ..oracle::ANCHOR_TO_REALITY
};
