use cantrip_api::*;
use cantrip_mechanics::{attach, choose, triggers};
use cantrip_oracle as oracle;

/// "You may attach to it any number of Auras on the battlefield and you may put onto the battlefield attached to it any number of Aura
/// cards that could enchant it from your graveyard and/or hand." Two instructions, the first
/// carried out before the second is (CR 608.2c): what could enchant Bruna is judged with the moved Auras on it. Whoever controls an Aura
/// on the battlefield keeps it (CR 701.3a), and only one that can legally enchant Bruna is moved or put there (CR 303.4j, the
/// rulings). None can once Bruna has left. The hand is hidden, so with a card in it the second question is asked whatever is there.
fn gather_auras(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, bruna) = (item.controller, item.object);
    let aura = g.words(bruna).subtype(Subtype::Aura);
    let around: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(aura)).collect();
    let movable: Vec<ObjectId> = around.iter().copied().filter(|&id| g.attached_to(id) != Some(bruna) && g.can_attach(id, bruna)).collect();
    let count = count_u32(movable.len());
    let moving = choose::cards_from_kind(g, you, bruna, Purpose::Attach, "Aura", around, movable, count, true)?;
    attach::attach_together(g, &moving, bruna)?;
    let mut cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    cards.extend(g.state().zone(Zone::hand(you)).to_vec());
    let mut able = Vec::new();
    for &card in &cards {
        if g.chars(card).has_subtype(aura) && g.could_enter_attached(card, you, bruna) {
            able.push(card);
        }
    }
    let count = count_u32(cards.len());
    let entering = choose::cards_from_kind(g, you, bruna, Purpose::PutOntoBattlefield, "Aura", cards, able, count, true)?;
    let entering: Vec<(ObjectId, PlayerId, ObjectId)> = entering.into_iter().map(|card| (card, you, bruna)).collect();
    g.put_all_onto_battlefield_attached(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        gather_auras,
        "Whenever Bruna attacks or blocks, you may attach to it any number of Auras on the battlefield and you may put onto the battlefield attached to it any number of Aura cards that could enchant it from your graveyard and/or hand.",
    )],
    ..oracle::BRUNA_LIGHT_OF_ALABASTER
};
