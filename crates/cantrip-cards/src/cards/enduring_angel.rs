use cantrip_api::*;
use cantrip_mechanics::{double, statics, triggers};
use cantrip_oracle as oracle;

/// "If your life total would be reduced to 0 or less" (CR 614.1a, 119.3, 120.3a): by any loss - damage's, an effect's, a cost's, or
/// a life total set to a number - judged with the player's other life results of the same event (`LifeChange::net`).
fn your_life_would_be_reduced_to_0_or_less(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l)
        if l.player == asker.controller && l.amount.is_negative() && i64::from(q.state().player(l.player).life) + l.net() <= 0)
}

fn your_life_is_not_reduced(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = 0;
    }
}

/// "Instead transform this creature and your life total becomes 3. Then if this creature didn't transform this way, you lose the
/// game." (CR 614.6, 119.5, 701.27a): a permanent with one face that has become a copy of this can't transform (the ruling). A token
/// created as a copy of this has both faces and can (CR 707.8a, newer than the ruling).
fn transform_and_life_becomes_3(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let angel = asker.source;
    let before = g.obj(angel).transformed;
    // The face it turns to has no "as this transforms" ability, so nothing is asked.
    let _ = g.transform(angel);
    g.set_life_total(asker.controller, 3);
    if g.obj(angel).transformed == before {
        g.lose_game(asker.controller);
    }
    Vec::new()
}

/// "Whenever this creature attacks, double your life total." (CR 701.10d).
fn double_your_life_total(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::life_total(g, item.controller);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_your_life_total,
        "Angelic Enforcer's power and toughness are each equal to your life total.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(triggers::THIS_ATTACKS, double_your_life_total, "Whenever this creature attacks, double your life total.")],
    ..oracle::ANGELIC_ENFORCER
};

pub static CARD: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        your_life_would_be_reduced_to_0_or_less,
        your_life_is_not_reduced,
        "If your life total would be reduced to 0 or less, instead transform this creature and your life total becomes 3. Then if this creature didn't transform this way, you lose the game.",
    )
    .then(transform_and_life_becomes_3)],
    back: Some(&BACK),
    ..oracle::ENDURING_ANGEL
};
