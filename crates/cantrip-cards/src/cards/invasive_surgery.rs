use cantrip_api::*;
use cantrip_mechanics::{delirium, library, targets};
use cantrip_oracle as oracle;

/// "Sorcery spell": a spell on the stack with the card type sorcery (CR 112.1). As in Warping Wail.
fn sorcery_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Sorcery))
}

/// "Counter target sorcery spell. Delirium — If there are four or more card types among cards in your graveyard, search the
/// graveyard, hand, and library of that spell's controller for any number of cards with the same name as that spell, exile
/// those cards, then that player shuffles." (CR 701.6a, 701.23, 201.2a). The spell is countered first, then delirium is
/// checked (CR 608.2); a countered sorcery of your own is in your graveyard by then and counts (the ruling).
fn counter_then_exile_the_same_names(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(spell);
    let names = library::object_names(g, spell);
    g.counter(spell);
    g.end_sentence();
    if delirium(g, item.controller) {
        library::exile_any_number_named_from_graveyard_hand_and_library(g, item.controller, controller, item.object, &names)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(sorcery_spell)], counter_then_exile_the_same_names),
    ..oracle::INVASIVE_SURGERY
};
