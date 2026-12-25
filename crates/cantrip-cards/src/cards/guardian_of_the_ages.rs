use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "If this creature has defender" (CR 603.4): asked as the creature attacks and again as the ability resolves.
fn this_has_defender(q: &dyn Query, me: &Asker) -> bool {
    q.chars(me.source).has(Keyword::Defender)
}

/// "It loses defender and gains trample" (CR 611.2a): both at once, with no duration, so for as long as it is on the battlefield.
fn loses_defender_and_gains_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    instruction(g, |g| {
        g.add_effect(this, this, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Defender])), Duration::Indefinite);
        g.add_effect(this, this, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        loses_defender_and_gains_trample,
        "When a creature attacks you or a planeswalker you control, if this creature has defender, it loses defender and gains trample.",
    )
    .condition(this_has_defender)],
    ..oracle::GUARDIAN_OF_THE_AGES
};
