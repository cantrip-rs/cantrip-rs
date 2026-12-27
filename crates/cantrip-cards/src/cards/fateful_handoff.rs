use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the mana value of target artifact or creature you control. An opponent gains control of that
/// permanent." (CR 121.1, 608.2c): the count is the target's mana value as the spell resolves, and the draw comes first. The opponent
/// is chosen without targeting, after the draw (CR 608.2d, 115.10a), and takes the permanent for good (CR 611.2a). Nothing at all if the
/// target is no longer legal (CR 608.2b).
fn draw_and_hand_it_over(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.draw(item.controller, g.mana_value(permanent));
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if let Some(opponent) = choose::player_about(g, item.controller, item.object, opponents, "GainControlOf", permanent)? {
        g.gain_control(item.object, permanent, opponent, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE_YOU_CONTROL], draw_and_hand_it_over),
    ..oracle::FATEFUL_HANDOFF
};
