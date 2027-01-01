use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "You may put an Aura or Equipment card from your hand or graveyard onto the battlefield attached to Danitha." (CR 303.4f, 303.4i,
/// 301.5e, 608.2d): an Aura that couldn't enchant her now, she being gone included, can't be chosen; an Equipment that can't be
/// attached to her enters unattached (the rulings), and one that can't enter is no choice (`choose::select`). The subtypes are words of
/// this card's text (CR 612.2). Asked whenever the hand holds a card, whatever it is (CR 400.2).
fn put_attached_to_her(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (aura, equipment) = (g.words(item.object).subtype(Subtype::Aura), g.words(item.object).subtype(Subtype::Equipment));
    let mut shown = g.state().zone(Zone::hand(you)).to_vec();
    shown.extend(g.state().graveyard_cards(you));
    let mut eligible = Vec::new();
    for &card in &shown {
        let chars = g.chars(card);
        if chars.has_subtype(aura) && !g.could_enter_attached(card, you, item.object) {
            continue;
        }
        if chars.has_subtype(aura) || chars.has_subtype(equipment) {
            eligible.push(card);
        }
    }
    let rule = Selection::listed(select::up_to(1), &shown, eligible).called("Aura or Equipment");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, shown, rule)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_attached(card, you, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        put_attached_to_her,
        "When Danitha enters, you may put an Aura or Equipment card from your hand or graveyard onto the battlefield attached to Danitha.",
    )],
    ..oracle::DANITHA_BENALIAS_HOPE
};
