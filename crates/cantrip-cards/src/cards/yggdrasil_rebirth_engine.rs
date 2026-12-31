use cantrip_api::*;
use cantrip_mechanics::{choose, select, top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Yggdrasil enters, exile all creature cards from your graveyard." (CR 701.13, 607.2a): together, linked to the object.
fn exile_your_creature_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "{T}: Exile the top three cards of your library." (CR 701.13, 607.2a): all of them at once, or what there is, linked too.
fn exile_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, 3);
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "Put a creature card exiled with Yggdrasil onto the battlefield under your control. It gains haste until end of turn." (CR
/// 607.2a, 608.2d): one of the creature cards exiled by this object's abilities, none of another object's.
fn put_an_exiled_creature_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let rule = select::creature_cards(select::exactly(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, exiled, rule)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    // One that can't enter stays in exile (CR 614.17a) and gets nothing.
    if g.is_on_battlefield(creature) {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, exile_your_creature_cards, "When Yggdrasil enters, exile all creature cards from your graveyard."),
        ability(TAP, exile_top_three, "{T}: Exile the top three cards of your library."),
        ability(
            cost("{4}").and(TAP),
            put_an_exiled_creature_onto_battlefield,
            "{4}, {T}: Put a creature card exiled with Yggdrasil onto the battlefield under your control. It gains haste until end of turn. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::YGGDRASIL_REBIRTH_ENGINE
};
