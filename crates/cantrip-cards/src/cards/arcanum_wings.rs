use cantrip_api::*;
use cantrip_mechanics::{attach, choose, select, statics, targets};
use cantrip_oracle as oracle;

/// "Exchange this Aura with an Aura card in your hand" (CR 702.65a-b): the Aura card enters attached to what this Aura enchants as this Aura
/// goes to your hand, both at once. Only an Aura card that could enchant that is offered. Neither half happens without the other, so
/// nothing does if this Aura has left the battlefield, phased out (CR 702.26b), is a token, which is no card (CR 111.6), or you don't
/// own it (CR 701.12d: cards in two zones are exchanged only if one player owns them all). Who controls it by then makes no difference.
fn exchange_with_an_aura_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    let yours = !g.obj(this).token && g.obj(this).owner == you;
    let Some(host) = g.attached_to(this).filter(|_| yours) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let auras: Vec<ObjectId> =
        hand.iter().copied().filter(|&id| g.chars(id).has_subtype(Subtype::Aura) && g.could_enter_attached(id, you, host)).collect();
    let rule = Selection::listed(select::up_to(1), &hand, auras).called("Aura");
    if let Some(&aura) = choose::select(g, you, this, Purpose::PutOntoBattlefield, hand, rule)?.first() {
        g.put_onto_battlefield_attached_and_into_hand(aura, you, host, this)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying.")],
    abilities: &[ability(
        cost("{2}{U}"),
        exchange_with_an_aura_in_hand,
        "Aura swap {2}{U} ({2}{U}: Exchange this Aura with an Aura card in your hand.)",
    )],
    ..oracle::ARCANUM_WINGS
};
