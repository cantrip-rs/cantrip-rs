use cantrip_api::*;
use cantrip_mechanics::statics::have_flying;
use cantrip_oracle as oracle;

/// "This creature has flying as long as you've cast an instant or sorcery spell this turn" (CR 611.3a, 601.2i): the source only,
/// while its controller has cast an instant or a sorcery this turn. The history holds every cast, countered and still-on-stack ones
/// included; a copy was not cast (CR 707.10), so it does not count.
fn itself_while_you_cast_an_instant_or_sorcery(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
        && q.history().casts_by(q.state().obj(source).controller).any(|cast| cast.is(CardType::Instant) || cast.is(CardType::Sorcery))
}

/// Leapfrog: flying (layer 6, CR 702.9a) is given only while the condition holds, so it is lost again when the turn ends.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_cast_an_instant_or_sorcery,
        have_flying,
        "This creature has flying as long as you've cast an instant or sorcery spell this turn.",
    )],
    ..oracle::LEAPFROG
};
