use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "Exile all permanents": together (CR 101.4), remembered as exiled with this spell (CR 607.2a). "For as long as any of those cards
/// remain exiled, at the beginning of each player's upkeep" (CR 603.7b): one delayed ability that triggers again and again.
fn exile_all_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.state().battlefield().to_vec();
    g.exile_with(&permanents, g.linked(item), false);
    let each_upkeep = DelayedWhen::EachStep { step: Step::Upkeep, on_turn_of: None };
    g.delayed_trigger(each_upkeep, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "That player returns one of the exiled cards they own to the battlefield": the player whose upkeep it is chooses it as the ability
/// resolves (CR 608.2d), among those that can be put onto the battlefield (the rulings), and it enters under their control.
fn that_player_returns_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = g.state().turn.active;
    let exiled = g.exiled_with(g.linked(item));
    let cards: Vec<ObjectId> = exiled.into_iter().filter(|&card| g.obj(card).owner == player && g.could_enter(card, player)).collect();
    for card in choose::select(g, player, item.object, Purpose::PutOntoBattlefield, cards, select::cards(select::exactly(1)))? {
        g.put_onto_battlefield(card, player, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_all_permanents),
    delayed: &[delayed_trigger(
        that_player_returns_one,
        "For as long as any of those cards remain exiled, at the beginning of each player's upkeep, that player returns one of the exiled cards they own to the battlefield.",
    )
    .condition(triggers::a_card_is_exiled_with_this)],
    ..oracle::DIMENSIONAL_BREACH
};
