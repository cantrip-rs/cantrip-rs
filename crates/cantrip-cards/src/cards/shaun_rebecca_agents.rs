use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Search your graveyard, hand, and library for a card named The Animus and put it onto the battlefield, then shuffle."
/// (CR 701.23, 201.2a, 701.24): the three searched together. One in a hidden zone may be left unfound (CR 701.23b); with one
/// in the graveyard, which is public, one has to be taken.
fn find_the_animus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let animus = g.card_id(&super::the_animus::CARD);
    let public = g.state().graveyard_cards(you).any(|card| library::object_has_name(g, card, animus));
    let count = if public { select::as_many_as_can(1) } else { select::up_to(1) };
    let rule = select::cards(count).with(select::named(animus));
    let found = library::search_with(g, you, you, item.object, SearchDestination::Battlefield, rule, &[Zone::graveyard(you), Zone::hand(you)])?;
    if let Some(&card) = found.first() {
        g.put_onto_battlefield(card, you, false)?;
    }
    g.end_sentence();
    g.shuffle(you);
    Ok(())
}

/// "{T}: Add {C}. When you do, mill two cards." (CR 605.1a, 603.12): a mana ability whose reflexive trigger is not one, so it
/// waits for the stack until whatever the mana is paying for is done (the ruling, 2024-07-05).
fn add_c_then_mill(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 1);
    let this = g.card_id(&CARD);
    g.reflexive_trigger(asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            find_the_animus,
            "When Shaun & Rebecca enters, search your graveyard, hand, and library for a card named The Animus and put it onto the battlefield, then shuffle.",
        ),
        mana_ability(TAP, add_by(add_c_then_mill), "{T}: Add {C}. When you do, mill two cards."),
    ],
    delayed: &[delayed_trigger(effects::you_mill::<2>, "When you do, mill two cards.")],
    ..oracle::SHAUN_REBECCA_AGENTS
};
