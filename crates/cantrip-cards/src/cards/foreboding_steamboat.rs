use cantrip_api::*;
use cantrip_mechanics::{choose, crew, players, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player chooses two nontoken, non-Vehicle creatures they control. Exile them until this Vehicle leaves the battlefield." (CR 101.4,
/// 610.3; the 2024-02-02 rulings): in turn order, each knowing the choices before theirs, then all are exiled together. A player with fewer
/// chooses what they have (CR 609.3), and a Steamboat already gone exiles nothing (CR 610.3b).
fn each_player_loses_two_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let creatures: Vec<ObjectId> = g
            .permanents_of(player)
            .into_iter()
            .filter(|&id| !g.obj(id).token && g.chars(id).is(CardType::Creature) && !g.chars(id).has_subtype(Subtype::Vehicle))
            .collect();
        chosen.extend(choose::select(g, player, item.object, Purpose::Exile, creatures, select::cards(select::exactly(2)))?);
        Ok(())
    })?;
    g.exile_with(&chosen, g.linked(item), true);
    Ok(())
}

/// "Put a card exiled with it into its owner's graveyard. If you do, investigate." (CR 607.2a, 608.2d): this ability's controller picks the
/// card, which no longer returns when the Steamboat leaves.
fn put_an_exiled_card_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutIntoGraveyard, exiled, select::cards(select::exactly(1)))?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.put_into_graveyard(&chosen);
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            each_player_loses_two_creatures,
            "When this Vehicle enters, each player chooses two nontoken, non-Vehicle creatures they control. Exile them until this Vehicle leaves the battlefield.",
        ),
        triggered(triggers::THIS_ATTACKS, put_an_exiled_card_into_graveyard, "Whenever this Vehicle attacks, put a card exiled with it into its owner's graveyard. If you do, investigate."),
        crew::crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::FOREBODING_STEAMBOAT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
