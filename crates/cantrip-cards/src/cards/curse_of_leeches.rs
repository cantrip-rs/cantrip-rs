use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "As this permanent transforms into Curse of Leeches, attach it to a player." (CR 701.27i, 701.3a): its controller chooses the
/// player as it turns over, one it can enchant (CR 303.4j). It targets no one, so a player with hexproof can be chosen. With no
/// player to choose it stays unattached.
fn attach_to_a_player(g: &mut dyn Game, asker: &Asker) -> Result<(), Suspend> {
    let players = g.state().apnap().filter(|&player| g.can_attach_to_player(asker.source, player)).collect();
    if let Some(player) = choose::player(g, asker.controller, asker.source, players, "is enchanted", 0)? {
        g.attach_to_player(asker.source, player);
    }
    Ok(())
}

/// The daybound face, Curse of Leeches. The nightbound face, Leeching Lurker, is a creature and no Aura: turned over to it, the
/// permanent becomes unattached (CR 704.5p). Its lifelink and nightbound are the core's, so the JSON gives the whole of that face.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    as_transforms: Some(attach_to_a_player),
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        effects::that_player_loses_life_you_gain_life::<1>,
        "At the beginning of enchanted player's upkeep, they lose 1 life and you gain 1 life.",
    )],
    ..oracle::CURSE_OF_LEECHES
};
