use cantrip_api::*;
use cantrip_mechanics::{choose, select, statics::itself};
use cantrip_oracle as oracle;

/// "This creature gets +2/+2 for each Aura attached to it" (CR 613.4c, 303.4): the Auras attached to it, counted as the layers
/// are worked out, and only Auras (an Equipment attached to it is not counted).
fn plus_two_plus_two_for_each_aura_attached(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let n = state.battlefield().iter().filter(|&&id| state.obj(id).attached_to == Some(source) && view.chars(id).has_subtype(Subtype::Aura)).count() as i32;
    chars.power = chars.power.map(|v| v + 2 * n);
    chars.toughness = chars.toughness.map(|v| v + 2 * n);
}

/// "Return this card from your graveyard to the battlefield. You may put an Aura card with mana value X or less from your hand onto
/// the battlefield attached to it. If you don't, exile this creature." (CR 400.7, 303.4i, 107.3a): the card returns as a new object,
/// which the Aura may then enchant (without targeting, CR 303.4f) if the Aura could enchant it; the choice is made as the ability
/// resolves. Nothing is put onto the battlefield if the card has left the graveyard (CR 400.7, the core skips it).
fn return_with_an_aura_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creature = g.put_onto_battlefield(item.object, you, false)?;
    let x = item.x;
    let auras: Vec<ObjectId> = g
        .state()
        .zone(Zone::hand(you))
        .to_vec()
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(Subtype::Aura) && g.mana_value(id) <= x && g.could_enter_attached(id, you, creature))
        .collect();
    match choose::select(g, you, creature, Purpose::PutOntoBattlefield, auras, select::cards(select::up_to(1)))?.first() {
        Some(&aura) => {
            g.put_onto_battlefield_attached(aura, you, creature)?;
        }
        // Only the creature that returned: a card that could not enter stays in its graveyard.
        None if g.is_on_battlefield(creature) => {
            g.exile(creature);
        }
        None => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself, plus_two_plus_two_for_each_aura_attached, "This creature gets +2/+2 for each Aura attached to it.")],
    abilities: &[ability(
        cost("{X}{W/B}{W/B}"),
        return_with_an_aura_from_hand,
        "{X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may put an Aura card with mana value X or less from your hand onto the battlefield attached to it. If you don't, exile this creature.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::EVERSHRIKE
};
