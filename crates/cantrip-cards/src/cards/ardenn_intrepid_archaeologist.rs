use cantrip_api::*;
use cantrip_mechanics::{attach, choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent or player" (CR 115.1): any permanent on the battlefield, or any player.
fn permanent_or_player(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT.filter)(q, asker, t) || (targets::PLAYER.filter)(q, asker, t)
}

/// "You may attach any number of Auras and Equipment you control to target permanent or player." (CR 701.3a, 303.4, 301.5):
/// chosen as the ability resolves from those that can legally be attached there (CR 701.3b; the official ruling), none
/// included, and attached together. A player can take only Auras. "Aura" and "Equipment" are words of Ardenn's text
/// (CR 612.2).
fn attach_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let words = g.words(item.object);
    let (aura, equipment) = (words.subtype(Subtype::Aura), words.subtype(Subtype::Equipment));
    let mine: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let c = g.chars(id);
            c.has_subtype(aura) || c.has_subtype(equipment)
        })
        .collect();
    if let Some(host) = targets::object(g, item, 0) {
        let able: Vec<ObjectId> = mine.into_iter().filter(|&id| g.can_attach(id, host)).collect();
        let chosen = choose::select(g, you, item.object, Purpose::Attach, able, select::cards(select::ANY_NUMBER))?;
        attach::attach_together(g, &chosen, host)?;
        return Ok(());
    }
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let able: Vec<ObjectId> =
        mine.into_iter().filter(|&id| g.obj(id).attached_player != Some(player) && g.can_attach_to_player(id, player)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Attach, able, select::cards(select::ANY_NUMBER))?;
    let ordered = g.timestamp_order(&chosen, NewTimestamp::AttachedToPlayer(player))?;
    instruction(g, |g| {
        for aura in ordered {
            g.attach_to_player(aura, player);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        attach_them,
        "At the beginning of combat on your turn, you may attach any number of Auras and Equipment you control to target permanent or player.",
    )
    .targets(&[target(permanent_or_player)])],
    ..oracle::ARDENN_INTREPID_ARCHAEOLOGIST
};
