use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Creature an opponent controls with greater power" (CR 115.1, 208.1): strictly more than Éowyn's power as it is, or as
/// she last existed (CR 608.2h), judged as the target is chosen and again on resolution (CR 608.2b).
fn stronger_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) != asker.controller
            && q.chars(id).power.is_some_and(|p| p > targets::power_or_last_known(q, asker.source)))
}

/// "Exile target creature ... Legendary creatures you control gain protection from each of that creature's colors until end of
/// turn." (CR 611.2c, 702.16): the colors it had on the battlefield (the ruling), and the legendary creatures you control now.
fn exile_and_protect_legends(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.chars(creature).colors;
    g.exile_all(&[creature]);
    g.end_sentence();
    effects::creatures_you_control_where_gain_protection(g, item, colors, |g, id| g.chars(id).supertypes.legendary);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_and_protect_legends,
        "When \u{c9}owyn enters, exile target creature an opponent controls with greater power. Legendary creatures you control gain protection from each of that creature's colors until end of turn.",
    )
    .targets(&[target(stronger_creature_an_opponent_controls)])],
    ..oracle::OWYN_FEARLESS_KNIGHT
};
