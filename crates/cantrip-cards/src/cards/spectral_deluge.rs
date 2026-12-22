use cantrip_api::*;
use cantrip_mechanics::{foretell, lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Return each creature your opponents control with toughness X or less to its owner's hand, where X is the number of Islands you
/// control." X is counted as the spell resolves (the ruling), "Islands" as the spell's text has the word (CR 612.2), and the
/// creatures return together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let island = lands::word(g, item.object, lands::sub(Subtype::Island));
    let x = permanents_with_subtype_you_control(g, you, island) as i32;
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(you)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).toughness.is_some_and(|toughness| toughness <= x))
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}{U}")),
    ..oracle::SPECTRAL_DELUGE
};
