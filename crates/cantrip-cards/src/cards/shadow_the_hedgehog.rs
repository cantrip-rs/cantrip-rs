use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever Shadow the Hedgehog or another creature you control with flash or haste dies" (CR 603.10a, 700.4): Shadow itself
/// whatever it has, or another creature of yours that had flash or haste as it last was on the battlefield.
fn shadow_or_a_hasty_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && q.controller(old) == me.controller && (chars.keywords.has(Keyword::Flash) || chars.keywords.has(Keyword::Haste))
    })?;
    Fired::PLAIN
}

/// "Each spell you cast has split second if mana from an artifact was spent to cast it" (CR 702.61a, 106.3, 601.2h, 613.1f): a
/// spell on the stack its caster cast, by the source each mana spent on it was as it produced it. A copy was not cast.
fn your_spells_paid_with_artifact_mana(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.state().obj(source).controller;
    q.state().obj(affected).zone.kind() == ZoneKind::Stack
        && q.history().casts_by(you).any(|cast| cast.spell == affected)
        && q.history().mana_from_spent_to_cast(affected, SourceKind::Artifact) > 0
}

/// Haste is a core keyword (CR 702.10).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, shadow_or_a_hasty_creature_dies),
        effects::draw_a_card,
        "Whenever Shadow the Hedgehog or another creature you control with flash or haste dies, draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_spells_paid_with_artifact_mana,
        statics::have_split_second,
        "Each spell you cast has split second if mana from an artifact was spent to cast it.",
    )
    .everywhere()],
    ..oracle::SHADOW_THE_HEDGEHOG
};
