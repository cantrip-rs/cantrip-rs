use cantrip_api::*;
use cantrip_mechanics::{choose, effects, prevention, statics, triggers};
use cantrip_oracle as oracle;

const BERZERKER: &str = "Berzerker \u{2014} Kh\u{e2}rn the Betrayer attacks or blocks each combat if able.";

/// "Prevent that damage and an opponent of your choice gains control of it." (CR 615.5, 616.1): the player is chosen, and gains control
/// for good, as part of the damage's event, before anything can be done about it (the ruling).
fn an_opponent_gains_control(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let _ = change_sides(g, asker);
    Vec::new()
}

fn change_sides(g: &mut dyn Game, asker: &Asker) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(asker.controller).collect();
    // With one opponent there is nothing to choose.
    let opponent = match opponents[..] {
        [only] => Some(only),
        _ => choose::player_about(g, asker.controller, asker.source, opponents, "GainControlOf", asker.source)?,
    };
    if let Some(opponent) = opponent {
        g.gain_control(asker.source, asker.source, opponent, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself, statics::attacks_each_combat_if_able, BERZERKER)],
    blocks_each_combat: &[|_, source, blocker| blocker == source],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and an opponent of its controller's choice gains control of it",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(an_opponent_gains_control),
    }],
    abilities: &[triggered(
        triggers::YOU_LOSE_CONTROL_OF_THIS,
        |g, item| effects::draw(g, item, 2),
        "Sigil of Corruption \u{2014} When you lose control of Kh\u{e2}rn the Betrayer, draw two cards.",
    )],
    ..oracle::KH_RN_THE_BETRAYER
};
