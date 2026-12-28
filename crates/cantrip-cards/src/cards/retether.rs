use cantrip_api::*;
use cantrip_mechanics::{attach, effects};
use cantrip_oracle as oracle;

/// "Return each Aura card from your graveyard to the battlefield. Only creatures can be enchanted this way." (CR 303.4f,
/// 303.4i): every Aura card there as the spell resolves, each on a creature it could enchant, whoever controls it, chosen by
/// you before any of them enters (the ruling, 2007-02-01), then all at once, one event (CR 603.6a). One that no creature
/// could take, an Aura for a player or a land among them, stays in the graveyard.
fn return_auras_onto_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let auras: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| g.chars(card).has_subtype(Subtype::Aura)).collect();
    let creatures = effects::creatures_on_the_battlefield(g);
    let entering = attach::choose_a_creature_for_each(g, you, &auras, &creatures)?;
    g.put_all_onto_battlefield_attached(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_auras_onto_creatures), ..oracle::RETETHER };
