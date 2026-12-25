use cantrip_api::*;
use cantrip_mechanics::{choose_color, players};
use cantrip_oracle as oracle;

/// "Each player chooses a color. Then exile each permanent unless it's colorless or it's only the color its controller chose."
/// Each player chooses a color in turn order from the active player (CR 101.4, 105.1); then every permanent that is neither
/// colorless nor exactly the one color its controller chose is exiled together (CR 406.2, 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<(PlayerId, Color)> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let color = choose_color(g, player, item.object)?;
        chosen.push((player, color));
        Ok(())
    })?;
    let battlefield = g.state().battlefield().to_vec();
    let mut doomed: Vec<ObjectId> = Vec::new();
    for id in battlefield {
        let colors = g.chars(id).colors;
        let controller = g.controller(id);
        let chose = chosen.iter().find(|(player, _)| *player == controller).map(|&(_, color)| color);
        let keep = colors.is_empty() || chose.is_some_and(|color| colors == ColorSet::of(color));
        if !keep {
            doomed.push(id);
        }
    }
    g.exile_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SELECTIVE_OBLITERATION
};
