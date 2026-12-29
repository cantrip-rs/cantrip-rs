use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target Human or artifact an opponent controls" (CR 115.1, 205.3m).
fn human_or_artifact_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    if !targets::permanent(q, id) || !q.state().opponents(asker.controller).any(|opponent| opponent == q.controller(id)) {
        return false;
    }
    let chars = q.chars(id);
    chars.is(CardType::Artifact) || chars.has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

/// "For as long as this creature remains on the battlefield, gain control of that permanent, it loses all abilities, and it can't
/// attack or block." (CR 611.2b, 613.1b, 613.1f): one effect, whoever comes to control either of them, on the permanent whatever it
/// becomes; nothing if this creature has already left (the ruling).
fn hoard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        let while_here = Duration::WhileSourceOnBattlefield;
        g.gain_control(item.object, permanent, item.controller, while_here);
        for kind in [EffectKind::LoseAllAbilities, EffectKind::CantAttack, EffectKind::CantBlock] {
            g.add_effect(item.object, permanent, kind, while_here);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        hoard,
        "When this creature enters, choose target Human or artifact an opponent controls. For as long as this creature remains on the battlefield, gain control of that permanent, it loses all abilities, and it can't attack or block.",
    )
    .targets(&[target(human_or_artifact_an_opponent_controls)])],
    ..oracle::OPPORTUNISTIC_DRAGON
};
